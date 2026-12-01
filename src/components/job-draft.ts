import { draftNumber, type AmountDraft } from "@/components/amount-rule-input"
import {
  fromDraft,
  toDraft,
  type ScheduleDraft,
} from "@/components/schedule-fields"
import { centsToInput } from "@/lib/money"
import {
  DEDUCTION_TYPES,
  EMPLOYER_CONTRIBUTION_TYPES,
  type DeductionType,
  type EmployerContributionType,
  type TaxTreatment,
} from "@/lib/paycheck/paycheck"
import type { BusinessDayRule } from "@/lib/paycheck/schedule"
import type { FilingStatus } from "@/lib/paycheck/tax-years"
import type { Job } from "@/server/income"

let nextKey = 0

export const newKey = () => nextKey++

export const FILING_LABELS: Record<FilingStatus, string> = {
  married_jointly: "Married filing jointly",
  single: "Single or married filing separately",
  head_of_household: "Head of household",
}

export interface DeductionDraft extends AmountDraft {
  key: number
  name: string
  type: DeductionType
  treatment: TaxTreatment
  appliesToBonus: boolean
  hsaCoverage: "self" | "family"
}

export interface ContributionDraft extends AmountDraft {
  key: number
  name: string
  type: EmployerContributionType
}

export interface SplitDraft extends AmountDraft {
  key: number
  accountId: string
}

export interface TaxDraft {
  mode: "none" | "percent" | "amount"
  value: string
  bonusPercent: string
}

export interface JobDraft {
  memberId: string
  employer: string
  payType: "salary" | "hourly"
  annual: string
  rate: string
  hours: string
  overtime: string
  schedule: ScheduleDraft
  rule: BusinessDayRule
  filingStatus: FilingStatus | ""
  multipleJobs: boolean
  dependents: string
  otherIncome: string
  w4Deductions: string
  extra: string
  stateTax: TaxDraft
  localTax: TaxDraft
  deductions: DeductionDraft[]
  contributions: ContributionDraft[]
  hasBonus: boolean
  bonus: AmountDraft
  bonusSchedule: ScheduleDraft
  bonusWithPaycheck: boolean
  depositAccountId: string
  splits: SplitDraft[]
}

const amountDraft = (
  mode: "percent" | "amount",
  value: number
): AmountDraft => ({
  mode,
  value: mode === "amount" ? centsToInput(value) : String(value),
})

const taxDraft = (tax: Job["stateTax"]): TaxDraft =>
  tax
    ? {
        mode: tax.mode,
        value:
          tax.mode === "amount" ? centsToInput(tax.value) : String(tax.value),
        bonusPercent: tax.bonusPercent === null ? "" : String(tax.bonusPercent),
      }
    : { mode: "none", value: "", bonusPercent: "" }

const fromTax = (tax: TaxDraft) =>
  tax.mode === "none"
    ? null
    : {
        mode: tax.mode,
        value: draftNumber(tax.value),
        bonusPercent:
          tax.bonusPercent.trim() === "" ? null : draftNumber(tax.bonusPercent),
      }

export const dollars = (value: string) => {
  const raw = value.replace(/[$,\s]/g, "")
  return raw !== "" && Number.isFinite(Number(raw))
    ? Number(raw).toLocaleString("en-US", {
        minimumFractionDigits: 2,
        maximumFractionDigits: 2,
      })
    : value
}

const toDollars = (value: string) =>
  value.trim() === "" ? 0 : draftNumber(value)

const fromRule = ({ mode, value }: AmountDraft) => ({
  mode,
  value: draftNumber(value),
})

export function jobDraft(
  job: Job | undefined,
  firstMemberId: number | undefined
): JobDraft {
  return {
    memberId: String(job?.memberId ?? firstMemberId ?? ""),
    employer: job?.employer ?? "",
    payType: job?.pay.type ?? "salary",
    annual:
      job?.pay.type === "salary" ? dollars(centsToInput(job.pay.annual)) : "",
    rate: job?.pay.type === "hourly" ? dollars(centsToInput(job.pay.rate)) : "",
    hours: job?.pay.type === "hourly" ? String(job.pay.hoursPerPeriod) : "80",
    overtime: job?.pay.type === "hourly" ? String(job.pay.overtimeHours) : "0",
    schedule: toDraft(job?.schedule, "semimonthly"),
    rule: job?.businessDayRule ?? "previous",
    filingStatus: job?.w4.filingStatus ?? "",
    multipleJobs: job?.w4.multipleJobs ?? false,
    dependents: dollars(centsToInput(job?.w4.dependentsAmount || null)),
    otherIncome: dollars(centsToInput(job?.w4.otherIncome || null)),
    w4Deductions: dollars(centsToInput(job?.w4.deductions || null)),
    extra: dollars(centsToInput(job?.w4.extraWithholding || null)),
    stateTax: taxDraft(job?.stateTax ?? null),
    localTax: taxDraft(job?.localTax ?? null),
    deductions:
      job?.deductions.map((d) => ({
        ...amountDraft(d.mode, d.value),
        key: newKey(),
        name: d.name,
        type: d.type,
        treatment: d.treatment,
        appliesToBonus: d.appliesToBonus,
        hsaCoverage: d.hsaCoverage,
      })) ?? [],
    contributions:
      job?.employerContributions.map((c) => ({
        ...amountDraft(c.mode, c.value),
        key: newKey(),
        name: c.name,
        type: c.type,
      })) ?? [],
    hasBonus: Boolean(job?.bonus),
    bonus: job?.bonus
      ? amountDraft(job.bonus.mode, job.bonus.value)
      : { mode: "amount", value: "" },
    bonusSchedule: toDraft(job?.bonus?.schedule, "quarterly"),
    bonusWithPaycheck: job?.bonus?.withPaycheck ?? false,
    depositAccountId: String(job?.depositAccountId ?? ""),
    splits:
      job?.splits.map((s) => ({
        ...amountDraft(s.mode, s.value),
        key: newKey(),
        accountId: String(s.accountId),
      })) ?? [],
  }
}

export function jobPayload(draft: JobDraft) {
  return {
    memberId: Number(draft.memberId),
    employer: draft.employer,
    pay:
      draft.payType === "salary"
        ? { type: "salary" as const, annual: draftNumber(draft.annual) }
        : {
            type: "hourly" as const,
            rate: draftNumber(draft.rate),
            hoursPerPeriod: draftNumber(draft.hours),
            overtimeHours: toDollars(draft.overtime),
          },
    schedule: fromDraft(draft.schedule),
    businessDayRule: draft.rule,
    w4: {
      filingStatus: draft.filingStatus,
      multipleJobs: draft.multipleJobs,
      dependentsAmount: toDollars(draft.dependents),
      otherIncome: toDollars(draft.otherIncome),
      deductions: toDollars(draft.w4Deductions),
      extraWithholding: toDollars(draft.extra),
    },
    stateTax: fromTax(draft.stateTax),
    localTax: fromTax(draft.localTax),
    deductions: draft.deductions.map((d) => ({
      ...fromRule(d),
      name: d.name,
      type: d.type,
      treatment: d.treatment,
      appliesToBonus: d.appliesToBonus,
      hsaCoverage: d.hsaCoverage,
    })),
    employerContributions: draft.contributions.map((c) => ({
      ...fromRule(c),
      name: c.name,
      type: c.type,
    })),
    bonus: draft.hasBonus
      ? {
          ...fromRule(draft.bonus),
          schedule: fromDraft(draft.bonusSchedule),
          withPaycheck: draft.bonusWithPaycheck,
        }
      : null,
    depositAccountId:
      draft.depositAccountId === "" ? null : Number(draft.depositAccountId),
    splits: draft.splits.map((s) => ({
      ...fromRule(s),
      accountId: Number(s.accountId),
    })),
  }
}

export const w4Adjusted = (draft: JobDraft) =>
  draft.multipleJobs ||
  [draft.dependents, draft.otherIncome, draft.w4Deductions, draft.extra].some(
    (value) => value.trim() !== ""
  )

export const w4Summary = (draft: JobDraft) =>
  [
    draft.filingStatus
      ? FILING_LABELS[draft.filingStatus]
      : "Filing status not chosen",
    draft.multipleJobs && "Step 2 checked",
    w4Adjusted(draft) && !draft.multipleJobs && "with adjustments",
  ]
    .filter(Boolean)
    .join(", ")

export const taxSummary = ({ stateTax, localTax }: JobDraft) =>
  [
    stateTax.mode !== "none" && "State tax",
    localTax.mode !== "none" && "local tax",
  ]
    .filter(Boolean)
    .join(" and ") || "None"

const plural = (n: number, word: string) => `${n} ${word}${n === 1 ? "" : "s"}`

export const deductionSummary = ({ deductions, contributions }: JobDraft) =>
  deductions.length + contributions.length === 0
    ? "None"
    : [
        deductions.length > 0 && plural(deductions.length, "deduction"),
        contributions.length > 0 &&
          plural(contributions.length, "employer contribution"),
      ]
        .filter(Boolean)
        .join(", ")

export const updateRow = <T extends { key: number }>(
  rows: T[],
  key: number,
  change: Partial<T>
) => rows.map((row) => (row.key === key ? { ...row, ...change } : row))

export const removeRow = <T extends { key: number }>(rows: T[], key: number) =>
  rows.filter((row) => row.key !== key)

export function retypeDeduction(
  deduction: DeductionDraft,
  type: DeductionType
): Partial<DeductionDraft> {
  const preset = DEDUCTION_TYPES[type]
  return {
    type,
    name:
      deduction.name && deduction.name !== DEDUCTION_TYPES[deduction.type].label
        ? deduction.name
        : preset.label,
    appliesToBonus: preset.limit !== null,
  }
}

export function retypeContribution(
  contribution: ContributionDraft,
  type: EmployerContributionType
): Partial<ContributionDraft> {
  return {
    type,
    name:
      contribution.name &&
      contribution.name !== EMPLOYER_CONTRIBUTION_TYPES[contribution.type]
        ? contribution.name
        : EMPLOYER_CONTRIBUTION_TYPES[type],
  }
}

export const newDeduction = (): DeductionDraft => ({
  key: newKey(),
  name: DEDUCTION_TYPES.traditional_401k.label,
  type: "traditional_401k",
  treatment: "pretax_income",
  mode: "percent",
  value: "",
  appliesToBonus: true,
  hsaCoverage: "self",
})

export const newContribution = (): ContributionDraft => ({
  key: newKey(),
  name: EMPLOYER_CONTRIBUTION_TYPES.retirement_match,
  type: "retirement_match",
  mode: "percent",
  value: "",
})

export const newSplit = (): SplitDraft => ({
  key: newKey(),
  accountId: "",
  mode: "amount",
  value: "",
})
