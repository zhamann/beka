import type { DatabaseSync } from "node:sqlite"

import type { z } from "astro/zod"

import {
  DEDUCTION_TYPES,
  isDeductionType,
  simulateYear,
  splitDeposit,
  typicalPaycheck,
  type JobSetup,
  type Paycheck,
  type Split,
} from "@/lib/paycheck/paycheck"
import {
  payDates,
  type BusinessDayRule,
  type Schedule,
} from "@/lib/paycheck/schedule"

import { getAccount } from "./accounts"
import { logChange } from "./activity"
import { transaction } from "./database"
import {
  BekaError,
  notFound,
  SQLITE_CONSTRAINT_FOREIGNKEY,
  translate,
} from "./errors"
import { listMembers, type Member } from "./household"
import { jobRow, otherIncomeRow, splitRow } from "./income-rows"

export type JobInput = Omit<JobSetup, "id"> & {
  depositAccountId: number | null
  splits: Split[]
}

export interface Job extends JobInput {
  id: number
  memberName: string
}

function toJob(db: DatabaseSync, row: z.output<typeof jobRow>): Job {
  return {
    ...row,
    splits: splitRow
      .array()
      .parse(
        db
          .prepare(
            "SELECT account_id AS accountId, mode, value FROM job_splits WHERE job_id = ? ORDER BY position"
          )
          .all(row.id)
      ),
  }
}

const jobSelect = `SELECT j.*, m.name AS memberName FROM jobs j JOIN members m ON m.id = j.member_id`

export function listJobs(db: DatabaseSync): Job[] {
  return jobRow
    .array()
    .parse(
      db
        .prepare(
          `${jobSelect} ORDER BY m.name COLLATE NOCASE, j.employer COLLATE NOCASE`
        )
        .all()
    )
    .map((row) => toJob(db, row))
}

export function getJob(db: DatabaseSync, id: number): Job {
  const row = jobRow
    .optional()
    .parse(db.prepare(`${jobSelect} WHERE j.id = ?`).get(id))
  if (!row) throw notFound("job")
  return toJob(db, row)
}

const missingReference = new BekaError(
  "not-found",
  "That person or account no longer exists."
)

function writeJob(db: DatabaseSync, input: JobInput, id?: number): number {
  const values = [
    input.memberId,
    input.employer.trim(),
    JSON.stringify(input.pay),
    JSON.stringify(input.schedule),
    input.businessDayRule,
    JSON.stringify(input.w4),
    input.stateTax && JSON.stringify(input.stateTax),
    input.localTax && JSON.stringify(input.localTax),
    JSON.stringify(input.deductions),
    JSON.stringify(input.employerContributions),
    input.bonus && JSON.stringify(input.bonus),
    input.depositAccountId,
  ]
  try {
    if (id === undefined) {
      id = Number(
        db
          .prepare(
            `INSERT INTO jobs (member_id, employer, pay, schedule, business_day_rule, w4,
             state_tax, local_tax, deductions, employer_contributions, bonus, deposit_account_id)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)`
          )
          .run(...values).lastInsertRowid
      )
    } else {
      db.prepare(
        `UPDATE jobs SET member_id = ?, employer = ?, pay = ?, schedule = ?, business_day_rule = ?,
         w4 = ?, state_tax = ?, local_tax = ?, deductions = ?, employer_contributions = ?,
         bonus = ?, deposit_account_id = ? WHERE id = ?`
      ).run(...values, id)
    }
    db.prepare("DELETE FROM job_splits WHERE job_id = ?").run(id)
    const insert = db.prepare(
      "INSERT INTO job_splits (job_id, position, account_id, mode, value) VALUES (?, ?, ?, ?, ?)"
    )
    input.splits.forEach((split, position) =>
      insert.run(id!, position, split.accountId, split.mode, split.value)
    )
  } catch (error) {
    translate(error, { [SQLITE_CONSTRAINT_FOREIGNKEY]: missingReference })
  }
  return id
}

function describeJob(job: Job): JobInput {
  return {
    memberId: job.memberId,
    employer: job.employer,
    pay: job.pay,
    schedule: job.schedule,
    businessDayRule: job.businessDayRule,
    w4: job.w4,
    stateTax: job.stateTax,
    localTax: job.localTax,
    deductions: job.deductions,
    employerContributions: job.employerContributions,
    bonus: job.bonus,
    depositAccountId: job.depositAccountId,
    splits: job.splits,
  }
}

export function createJob(db: DatabaseSync, input: JobInput): Job {
  return transaction(db, () => {
    const job = getJob(db, writeJob(db, input))
    logChange(db, {
      action: "create",
      entity: "job",
      entityId: job.id,
      summary: `Added ${job.memberName}'s job at ${job.employer}`,
      after: describeJob(job),
    })
    return job
  })
}

export function updateJob(db: DatabaseSync, id: number, input: JobInput): Job {
  return transaction(db, () => {
    const before = getJob(db, id)
    writeJob(db, input, id)
    const after = getJob(db, id)
    logChange(db, {
      action: "update",
      entity: "job",
      entityId: id,
      summary: `Updated ${after.memberName}'s job at ${after.employer}`,
      before: describeJob(before),
      after: describeJob(after),
    })
    return after
  })
}

export function deleteJob(db: DatabaseSync, id: number) {
  transaction(db, () => {
    const before = getJob(db, id)
    db.prepare("DELETE FROM jobs WHERE id = ?").run(id)
    logChange(db, {
      action: "delete",
      entity: "job",
      entityId: id,
      summary: `Removed ${before.memberName}'s job at ${before.employer}`,
      before: describeJob(before),
    })
  })
}

export interface OtherIncomeInput {
  memberId: number
  name: string
  amount: number
  schedule: Schedule
  businessDayRule: BusinessDayRule
  taxable: boolean
  accountId: number | null
}

export interface OtherIncome extends OtherIncomeInput {
  id: number
  memberName: string
}

const otherSelect = `SELECT o.*, m.name AS memberName FROM other_income o JOIN members m ON m.id = o.member_id`

export function listOtherIncome(db: DatabaseSync): OtherIncome[] {
  return otherIncomeRow
    .array()
    .parse(
      db
        .prepare(
          `${otherSelect} ORDER BY m.name COLLATE NOCASE, o.name COLLATE NOCASE`
        )
        .all()
    )
}

export function getOtherIncome(db: DatabaseSync, id: number): OtherIncome {
  const income = otherIncomeRow
    .optional()
    .parse(db.prepare(`${otherSelect} WHERE o.id = ?`).get(id))
  if (!income) throw notFound("income")
  return income
}

function writeOtherIncome(
  db: DatabaseSync,
  input: OtherIncomeInput,
  id?: number
): number {
  const values = [
    input.memberId,
    input.name.trim(),
    input.amount,
    JSON.stringify(input.schedule),
    input.businessDayRule,
    input.taxable ? 1 : 0,
    input.accountId,
  ]
  try {
    if (id === undefined) {
      return Number(
        db
          .prepare(
            `INSERT INTO other_income (member_id, name, amount, schedule, business_day_rule, taxable, account_id)
             VALUES (?, ?, ?, ?, ?, ?, ?)`
          )
          .run(...values).lastInsertRowid
      )
    }
    db.prepare(
      `UPDATE other_income SET member_id = ?, name = ?, amount = ?, schedule = ?,
       business_day_rule = ?, taxable = ?, account_id = ? WHERE id = ?`
    ).run(...values, id)
    return id
  } catch (error) {
    translate(error, { [SQLITE_CONSTRAINT_FOREIGNKEY]: missingReference })
  }
}

export function createOtherIncome(
  db: DatabaseSync,
  input: OtherIncomeInput
): OtherIncome {
  return transaction(db, () => {
    const income = getOtherIncome(db, writeOtherIncome(db, input))
    logChange(db, {
      action: "create",
      entity: "other_income",
      entityId: income.id,
      summary: `Added ${income.memberName}'s ${income.name}`,
      after: income,
    })
    return income
  })
}

export function updateOtherIncome(
  db: DatabaseSync,
  id: number,
  input: OtherIncomeInput
): OtherIncome {
  return transaction(db, () => {
    const before = getOtherIncome(db, id)
    writeOtherIncome(db, input, id)
    const after = getOtherIncome(db, id)
    logChange(db, {
      action: "update",
      entity: "other_income",
      entityId: id,
      summary: `Updated ${after.memberName}'s ${after.name}`,
      before,
      after,
    })
    return after
  })
}

export function deleteOtherIncome(db: DatabaseSync, id: number) {
  transaction(db, () => {
    const before = getOtherIncome(db, id)
    db.prepare("DELETE FROM other_income WHERE id = ?").run(id)
    logChange(db, {
      action: "delete",
      entity: "other_income",
      entityId: id,
      summary: `Removed ${before.memberName}'s ${before.name}`,
      before,
    })
  })
}

export interface DepositPart {
  accountId: number | null
  accountName: string | null
  amount: number
}

export interface Deposit {
  date: string
  memberId: number
  memberName: string
  source:
    | { kind: "job"; jobId: number; employer: string; paycheck: Paycheck }
    | { kind: "other"; incomeId: number; name: string; taxable: boolean }
  amount: number
  parts: DepositPart[]
}

export interface Totals {
  gross: number
  federal: number
  socialSecurity: number
  medicare: number
  state: number
  local: number
  retirement: number
  hsa: number
  otherDeductions: number
  employer: number
  otherIncome: number
  deposited: number
}

const emptyTotals = (): Totals => ({
  gross: 0,
  federal: 0,
  socialSecurity: 0,
  medicare: 0,
  state: 0,
  local: 0,
  retirement: 0,
  hsa: 0,
  otherDeductions: 0,
  employer: 0,
  otherIncome: 0,
  deposited: 0,
})

const isTotalKey = (key: string): key is keyof Totals =>
  Object.hasOwn(emptyTotals(), key)

function addPaycheck(totals: Totals, paycheck: Paycheck) {
  totals.gross += paycheck.gross
  totals.federal += paycheck.taxes.federal
  totals.socialSecurity += paycheck.taxes.socialSecurity
  totals.medicare += paycheck.taxes.medicare
  totals.state += paycheck.taxes.state
  totals.local += paycheck.taxes.local
  for (const line of [...paycheck.pretax, ...paycheck.posttax]) {
    const limit = isDeductionType(line.type)
      ? DEDUCTION_TYPES[line.type].limit
      : null
    if (limit === "hsa") totals.hsa += line.amount
    else if (limit) totals.retirement += line.amount
    else totals.otherDeductions += line.amount
  }
  totals.employer += paycheck.employer.reduce(
    (sum, line) => sum + line.amount,
    0
  )
  totals.deposited += paycheck.net
}

export interface IncomeYear {
  year: number
  taxTablesCurrent: boolean
  deposits: Deposit[]
  byMember: { member: Member; totals: Totals }[]
  household: Totals
  monthly: number
  typical: Map<number, Paycheck>
}

export function incomeYear(db: DatabaseSync, year: number): IncomeYear {
  const members = listMembers(db)
  const jobs = listJobs(db)
  const others = listOtherIncome(db)
  const accountNames = new Map<number, string>()
  const accountName = (id: number | null) => {
    if (id === null) return null
    const name = accountNames.get(id) ?? getAccount(db, id).name
    accountNames.set(id, name)
    return name
  }
  const parts = (amount: number, mainId: number | null, splits: Split[]) =>
    splitDeposit(amount, mainId, splits).map((part) =>
      Object.assign(part, { accountName: accountName(part.accountId) })
    )

  const deposits: Deposit[] = []
  const typical = new Map<number, Paycheck>()
  let taxTablesCurrent = true
  const byMember = members.map((member) => {
    const totals = emptyTotals()
    const memberJobs = jobs.filter((job) => job.memberId === member.id)
    const result = simulateYear(memberJobs, member.birthYear, year)
    if (memberJobs.length > 0) taxTablesCurrent &&= result.taxTablesCurrent
    for (const job of memberJobs) {
      const check = typicalPaycheck(result, job.id)
      if (check) typical.set(job.id, check)
    }
    for (const paycheck of result.paychecks) {
      const job = memberJobs.find((j) => j.id === paycheck.jobId)
      if (!job) continue
      addPaycheck(totals, paycheck)
      deposits.push({
        date: paycheck.date,
        memberId: member.id,
        memberName: member.name,
        source: {
          kind: "job",
          jobId: job.id,
          employer: job.employer,
          paycheck,
        },
        amount: paycheck.net,
        parts: parts(paycheck.net, job.depositAccountId, job.splits),
      })
    }
    for (const income of others.filter((o) => o.memberId === member.id)) {
      for (const date of payDates(
        income.schedule,
        income.businessDayRule,
        year
      )) {
        totals.otherIncome += income.amount
        totals.deposited += income.amount
        deposits.push({
          date,
          memberId: member.id,
          memberName: member.name,
          source: {
            kind: "other",
            incomeId: income.id,
            name: income.name,
            taxable: income.taxable,
          },
          amount: income.amount,
          parts: parts(income.amount, income.accountId, []),
        })
      }
    }
    return { member, totals }
  })

  const household = emptyTotals()
  for (const { totals } of byMember) {
    for (const key of Object.keys(household).filter(isTotalKey))
      household[key] += totals[key]
  }
  return {
    year,
    taxTablesCurrent,
    deposits: deposits.toSorted(
      (a, b) =>
        a.date.localeCompare(b.date) || a.memberName.localeCompare(b.memberName)
    ),
    byMember,
    household,
    monthly: byMember.reduce(
      (sum, { totals }) => sum + Math.round(totals.deposited / 12),
      0
    ),
    typical,
  }
}
