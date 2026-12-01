import { existsSync, readFileSync, rmSync } from "node:fs"
import { dirname, resolve } from "node:path"
import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { operations } from "@/actions"
import { perform } from "@/actions/operation"
import { today } from "@/lib/dates"
import { withReferences } from "@/lib/import-rows"
import { FREQUENCIES } from "@/lib/recurring"

import { listAccounts } from "./accounts"
import { listRewardCategories } from "./cards"
import { listCategories } from "./categories"
import { closeDatabase, databasePath, getDatabase } from "./database"
import { listMembers } from "./household"
import { importTransactions, previewImport } from "./imports"
import { listRecurring } from "./recurring"
import { confirmRecurring, setTransactionRecurring } from "./recurring-changes"

const seedBalance = z.object({ amount: z.number(), asOf: z.string() }).nullish()
const reference = z.string().nullish()

const seedSchema = z.object({
  members: z
    .array(z.object({ name: z.string(), birthYear: z.number().nullish() }))
    .optional(),
  accounts: z
    .array(z.looseObject({ owner: reference, balance: seedBalance }))
    .optional(),
  loans: z
    .array(
      z.looseObject({
        owner: reference,
        balance: seedBalance,
        terms: z.record(z.string(), z.unknown()),
      })
    )
    .optional(),
  rewardCategories: z.array(z.string()).optional(),
  cards: z
    .array(
      z.looseObject({
        owner: reference,
        balance: seedBalance,
        terms: z.looseObject({
          bonuses: z.array(z.looseObject({ category: z.string() })).optional(),
        }),
      })
    )
    .optional(),
  jobs: z
    .array(
      z.looseObject({
        member: z.string(),
        depositAccount: reference,
        splits: z.array(z.looseObject({ account: z.string() })).optional(),
      })
    )
    .optional(),
  otherIncome: z
    .array(z.looseObject({ member: z.string(), account: reference }))
    .optional(),
  transactions: z.string().optional(),
  recurring: z
    .object({
      confirmSuggestions: z
        .union([z.boolean(), z.array(z.string())])
        .optional(),
      flag: z
        .array(
          z.object({ merchant: z.string(), frequency: z.enum(FREQUENCIES) })
        )
        .optional(),
      manual: z
        .array(z.looseObject({ category: reference, account: reference }))
        .optional(),
    })
    .optional(),
})

export type Seed = z.infer<typeof seedSchema>

export function readSeed(path: string): Seed {
  const seed = seedSchema.parse(JSON.parse(readFileSync(path, "utf8")))
  if (!seed.transactions) return seed
  const csv = resolve(dirname(path), seed.transactions)
  if (!existsSync(csv)) return seed
  return { ...seed, transactions: readFileSync(csv, "utf8") }
}

const latestCharge = z.object({ id: z.number() }).optional()

export function loadSeed(
  seed: Seed,
  { replace = false, on = today() } = {}
): { steps: string[] } {
  if (replace) {
    closeDatabase()
    for (const suffix of ["", "-wal", "-shm"])
      rmSync(`${databasePath()}${suffix}`, { force: true })
  }
  const db: DatabaseSync = getDatabase()
  if (listMembers(db).length > 0 || listAccounts(db).length > 0) {
    throw new Error(
      "The database already has data. Seed with replace to start over."
    )
  }
  const steps: string[] = []
  const member = (name: string | null | undefined) => {
    if (!name) return null
    const found = listMembers(db).find((m) => m.name === name)
    if (!found) throw new Error(`No household member named ${name}.`)
    return found.id
  }
  const account = (name: string | null | undefined) => {
    if (!name) return null
    const found = [
      ...listAccounts(db),
      ...listAccounts(db, { archived: true }),
    ].find((a) => a.name === name)
    if (!found) throw new Error(`No account named ${name}.`)
    return found.id
  }
  const category = (name: string | null | undefined) => {
    if (!name) return null
    const found = listCategories(db).find((c) => c.name === name)
    if (!found) throw new Error(`No category named ${name}.`)
    return found.id
  }
  const accountDefaults = { subtype: "", institution: "", last4: "", notes: "" }

  for (const m of seed.members ?? [])
    perform(operations.createMember, { birthYear: null, ...m })
  for (const { owner, balance, ...a } of seed.accounts ?? []) {
    perform(operations.createAccount, {
      ...accountDefaults,
      ...a,
      ownerId: member(owner),
      balance: balance ?? null,
    })
  }
  for (const { owner, balance, terms, ...l } of seed.loans ?? []) {
    perform(operations.createLoan, {
      ...accountDefaults,
      ...l,
      ownerId: member(owner),
      terms: { dueDay: null, originalAmount: null, escrow: null, ...terms },
      balance: balance ?? null,
    })
  }
  for (const categoryName of seed.rewardCategories ?? [])
    perform(operations.createRewardCategory, { name: categoryName })
  for (const { owner, balance, terms, ...c } of seed.cards ?? []) {
    const rewardCategories = listRewardCategories(db)
    perform(operations.createCard, {
      ...accountDefaults,
      ...c,
      ownerId: member(owner),
      terms: {
        pointValue: 1,
        annualFee: 0,
        annualFeeMonth: null,
        foreignTransactionFee: false,
        creditLimit: null,
        apr: null,
        statementDueDay: null,
        carriesBalance: false,
        credits: [],
        ...terms,
        bonuses: (terms.bonuses ?? []).map(
          ({ category: categoryName, ...bonus }) =>
            Object.assign(
              {
                cap: null,
                capPeriod: null,
                condition: "",
                year: null,
                quarter: null,
              },
              bonus,
              {
                rewardCategoryId: rewardCategories.find(
                  (r) => r.name === categoryName
                )?.id,
              }
            )
        ),
      },
      balance: balance ?? null,
    })
  }
  steps.push(
    `${listMembers(db).length} people, ${listAccounts(db).length} accounts`
  )

  for (const {
    member: memberName,
    depositAccount,
    splits,
    ...job
  } of seed.jobs ?? []) {
    perform(operations.createJob, {
      stateTax: null,
      localTax: null,
      deductions: [],
      employerContributions: [],
      bonus: null,
      businessDayRule: "previous",
      ...job,
      memberId: member(memberName),
      depositAccountId: account(depositAccount),
      splits: (splits ?? []).map(({ account: accountName, ...split }) =>
        Object.assign(split, { accountId: account(accountName) })
      ),
    })
  }
  for (const {
    member: memberName,
    account: accountName,
    ...income
  } of seed.otherIncome ?? []) {
    perform(operations.createOtherIncome, {
      businessDayRule: "previous",
      taxable: false,
      ...income,
      memberId: member(memberName),
      accountId: account(accountName),
    })
  }

  if (seed.transactions) {
    const preview = previewImport(db, seed.transactions)
    const problems = preview.rows.filter((r) => r.errors.length)
    if (preview.fileError || problems.length) {
      throw new Error(
        preview.fileError ??
          problems
            .slice(0, 10)
            .map((r) => `Line ${r.line}: ${r.errors.join(" ")}`)
            .join("\n")
      )
    }
    const result = importTransactions(
      db,
      preview.rows.flatMap(withReferences).map((r) => ({
        date: r.date,
        merchant: r.merchant,
        description: r.description,
        amount: r.amount,
        categoryId: r.categoryId,
        accountId: r.accountId,
        notes: r.notes,
      })),
      "seed",
      on
    )
    steps.push(`${result.added} transactions`)
  }

  const confirm = seed.recurring?.confirmSuggestions
  if (confirm) {
    for (const suggestion of listRecurring(db, {
      statuses: ["suggested"],
      on,
    })) {
      if (confirm === true || confirm.includes(suggestion.merchant))
        confirmRecurring(db, suggestion.id)
    }
  }
  for (const { merchant, frequency } of seed.recurring?.flag ?? []) {
    const latest = latestCharge.parse(
      db
        .prepare(
          "SELECT id FROM transactions WHERE lower(merchant) = lower(?) AND amount < 0 ORDER BY date DESC LIMIT 1"
        )
        .get(merchant)
    )
    if (latest) setTransactionRecurring(db, latest.id, frequency)
  }
  for (const {
    category: categoryName,
    account: accountName,
    ...payment
  } of seed.recurring?.manual ?? []) {
    perform(operations.createRecurring, {
      merchant: "",
      amountMode: "latest",
      matchMode: "any",
      anchorDate: null,
      ...payment,
      categoryId: category(categoryName),
      accountId: account(accountName),
    })
  }
  steps.push(`${listRecurring(db, { on }).length} recurring payments`)
  return { steps }
}
