import { z } from "astro/zod"

import {
  DEDUCTION_TYPE_KEYS,
  EMPLOYER_CONTRIBUTION_TYPE_KEYS,
  TAX_TREATMENTS,
} from "@/lib/paycheck/paycheck"
import { FILING_STATUSES } from "@/lib/paycheck/tax-years"

import { jsonColumn, sqliteBoolean } from "./database"

const stored = <S extends z.ZodType>(schema: S) => jsonColumn.pipe(schema)

const amountRule = z.object({
  mode: z.enum(["percent", "amount"]),
  value: z.number(),
})

const schedule = z.discriminatedUnion("kind", [
  z.object({ kind: z.enum(["weekly", "biweekly"]), anchor: z.string() }),
  z.object({
    kind: z.literal("semimonthly"),
    days: z.tuple([z.number(), z.number()]),
  }),
  z.object({ kind: z.literal("monthly"), day: z.number() }),
  z.object({
    kind: z.literal("quarterly"),
    month: z.number(),
    day: z.number(),
  }),
  z.object({ kind: z.literal("yearly"), month: z.number(), day: z.number() }),
])

const businessDayRule = z.enum(["previous", "next", "none"])

const localTax = amountRule.extend({ bonusPercent: z.number().nullable() })

export const jobRow = z
  .object({
    id: z.number(),
    member_id: z.number(),
    memberName: z.string(),
    employer: z.string(),
    pay: stored(
      z.discriminatedUnion("type", [
        z.object({ type: z.literal("salary"), annual: z.number() }),
        z.object({
          type: z.literal("hourly"),
          rate: z.number(),
          hoursPerPeriod: z.number(),
          overtimeHours: z.number(),
        }),
      ])
    ),
    schedule: stored(schedule),
    business_day_rule: businessDayRule,
    w4: stored(
      z.object({
        filingStatus: z.enum(FILING_STATUSES),
        multipleJobs: z.boolean(),
        dependentsAmount: z.number(),
        otherIncome: z.number(),
        deductions: z.number(),
        extraWithholding: z.number(),
      })
    ),
    state_tax: stored(localTax).nullable(),
    local_tax: stored(localTax).nullable(),
    deductions: stored(
      z.array(
        amountRule.extend({
          name: z.string(),
          type: z.enum(DEDUCTION_TYPE_KEYS),
          treatment: z.enum(TAX_TREATMENTS),
          appliesToBonus: z.boolean(),
          hsaCoverage: z.enum(["self", "family"]),
        })
      )
    ),
    employer_contributions: stored(
      z.array(
        amountRule.extend({
          name: z.string(),
          type: z.enum(EMPLOYER_CONTRIBUTION_TYPE_KEYS),
        })
      )
    ),
    bonus: stored(
      amountRule.extend({ schedule, withPaycheck: z.boolean() })
    ).nullable(),
    deposit_account_id: z.number().nullable(),
  })
  .transform((row) => ({
    id: row.id,
    memberId: row.member_id,
    memberName: row.memberName,
    employer: row.employer,
    pay: row.pay,
    schedule: row.schedule,
    businessDayRule: row.business_day_rule,
    w4: row.w4,
    stateTax: row.state_tax,
    localTax: row.local_tax,
    deductions: row.deductions,
    employerContributions: row.employer_contributions,
    bonus: row.bonus,
    depositAccountId: row.deposit_account_id,
  }))

export const splitRow = amountRule.extend({ accountId: z.number() })

export const otherIncomeRow = z
  .object({
    id: z.number(),
    member_id: z.number(),
    memberName: z.string(),
    name: z.string(),
    amount: z.number(),
    schedule: stored(schedule),
    business_day_rule: businessDayRule,
    taxable: sqliteBoolean,
    account_id: z.number().nullable(),
  })
  .transform((row) => ({
    id: row.id,
    memberId: row.member_id,
    memberName: row.memberName,
    name: row.name,
    amount: row.amount,
    schedule: row.schedule,
    businessDayRule: row.business_day_rule,
    taxable: row.taxable,
    accountId: row.account_id,
  }))
