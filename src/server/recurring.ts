import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { daysBetween, parseIsoDate, toIsoDate, today } from "@/lib/dates"
import {
  FREQUENCIES,
  INTERVALS,
  monthlyEquivalent,
  NEAR_AMOUNT,
  type Frequency,
} from "@/lib/recurring"

import { notFound } from "./errors"

const RECURRING_STATUSES = [
  "suggested",
  "active",
  "ended",
  "dismissed",
] as const

export type RecurringStatus = (typeof RECURRING_STATUSES)[number]

export const recurringRow = z.object({
  id: z.number(),
  merchant: z.string(),
  name: z.string(),
  frequency: z.enum(FREQUENCIES),
  matchMode: z.enum(["any", "near"]),
  referenceAmount: z.number().nullable(),
  amountMode: z.enum(["latest", "average"]),
  manualAmount: z.number().nullable(),
  anchorDate: z.string().nullable(),
  categoryId: z.number().nullable(),
  accountId: z.number().nullable(),
  cardId: z.number().nullable(),
  status: z.enum(RECURRING_STATUSES),
  checkedAt: z.string().nullable(),
  createdAt: z.string(),
})

export type RecurringRow = z.infer<typeof recurringRow>

export const chargeRow = z.object({
  id: z.number(),
  date: z.string(),
  amount: z.number(),
  accountId: z.number(),
  accountName: z.string(),
  categoryName: z.string(),
})

export type Charge = z.infer<typeof chargeRow>

const named = z.object({ name: z.string() })
const linkCandidate = z.object({
  id: z.number(),
  amount: z.number(),
  merchant: z.string(),
  description: z.string(),
})
export interface RecurringPayment extends RecurringRow {
  charges: Charge[]
  amount: number
  monthly: number
  lastCharge: string | null
  nextCharge: string | null
  categoryName: string | null
  accountName: string | null
  overdue: boolean
}

export const selectRecurring = `SELECT id, merchant, name, frequency, match_mode AS matchMode,
  reference_amount AS referenceAmount, amount_mode AS amountMode,
  manual_amount AS manualAmount, anchor_date AS anchorDate, category_id AS categoryId,
  account_id AS accountId, card_id AS cardId, status, checked_at AS checkedAt,
  created_at AS createdAt FROM recurring`

export function stepDate(iso: string, frequency: Frequency, times = 1): string {
  const date = parseIsoDate(iso)
  if (frequency === "weekly" || frequency === "biweekly") {
    date.setDate(date.getDate() + times * (frequency === "weekly" ? 7 : 14))
    return toIsoDate(date)
  }
  const months =
    { monthly: 1, quarterly: 3, semiannual: 6, yearly: 12 }[frequency] * times
  const day = date.getDate()
  const target = new Date(date.getFullYear(), date.getMonth() + months, 1)
  const last = new Date(
    target.getFullYear(),
    target.getMonth() + 1,
    0
  ).getDate()
  target.setDate(Math.min(day, last))
  return toIsoDate(target)
}

export function nearAmount(amount: number, reference: number) {
  return Math.abs(amount - reference) <= reference * NEAR_AMOUNT
}

function charges(db: DatabaseSync, recurringId: number): Charge[] {
  return chargeRow.array().parse(
    db
      .prepare(
        `SELECT t.id, t.date, -t.amount AS amount, t.account_id AS accountId, a.name AS accountName,
       c.name AS categoryName FROM transactions t
       JOIN accounts a ON a.id = t.account_id JOIN categories c ON c.id = t.category_id
       WHERE t.recurring_id = ? ORDER BY t.date DESC, t.id DESC`
      )
      .all(recurringId)
  )
}

function describe(
  db: DatabaseSync,
  row: RecurringRow,
  on: string
): RecurringPayment {
  const linked = charges(db, row.id)
  const [latest] = linked
  const lastCharge = latest?.date ?? null
  const yearAgo = stepDate(on, "yearly", -1)
  const recent = linked.filter((c) => c.date > yearAgo)
  let amount = row.manualAmount ?? 0
  if (row.cardId === null && latest) {
    amount =
      row.amountMode === "average" && recent.length > 0
        ? Math.round(
            recent.reduce((sum, c) => sum + c.amount, 0) / recent.length
          )
        : latest.amount
  }
  const names = (table: "categories" | "accounts", id: number | null) =>
    id === null
      ? null
      : (named
          .optional()
          .parse(db.prepare(`SELECT name FROM ${table} WHERE id = ?`).get(id))
          ?.name ?? null)

  let nextCharge: string | null = null
  const from = lastCharge ?? row.anchorDate
  if (from) {
    nextCharge = lastCharge ? stepDate(from, row.frequency) : from
    for (let i = 0; nextCharge < on && i < 1000; i++)
      nextCharge = stepDate(nextCharge, row.frequency)
  }
  const { days, tolerance } = INTERVALS[row.frequency]
  const quietSince = [lastCharge, row.checkedAt]
    .filter((date): date is string => date !== null)
    .toSorted()
    .at(-1)
  const overdue =
    row.status === "active" &&
    lastCharge !== null &&
    quietSince !== undefined &&
    daysBetween(quietSince, on) > 2 * days + tolerance

  return {
    ...row,
    charges: linked,
    amount,
    monthly: monthlyEquivalent(amount, row.frequency),
    lastCharge,
    nextCharge,
    categoryName: latest?.categoryName ?? names("categories", row.categoryId),
    accountName: latest?.accountName ?? names("accounts", row.accountId),
    overdue,
  }
}

export function listRecurring(
  db: DatabaseSync,
  {
    statuses = ["active"],
    on = today(),
  }: { statuses?: RecurringStatus[]; on?: string } = {}
): RecurringPayment[] {
  const rows = recurringRow.array().parse(
    db
      .prepare(
        `${selectRecurring} WHERE status IN (${statuses.map(() => "?").join(", ")})
       AND (card_id IS NULL OR card_id IN (SELECT id FROM accounts WHERE archived_at IS NULL))
       ORDER BY name COLLATE NOCASE`
      )
      .all(...statuses)
  )
  return rows.map((row) => describe(db, row, on))
}

export function getRecurring(
  db: DatabaseSync,
  id: number,
  on = today()
): RecurringPayment {
  const row = recurringRow
    .optional()
    .parse(db.prepare(`${selectRecurring} WHERE id = ?`).get(id))
  if (!row) throw notFound("recurring payment")
  return describe(db, row, on)
}

export function recurringMonthly(db: DatabaseSync, on = today()): number {
  return listRecurring(db, { on }).reduce(
    (sum, payment) => sum + payment.monthly,
    0
  )
}

export function linkRecurring(db: DatabaseSync): number {
  const payments = recurringRow
    .array()
    .parse(db.prepare(`${selectRecurring} WHERE status = 'active'`).all())
  const update = db.prepare(
    "UPDATE transactions SET recurring_id = ? WHERE id = ?"
  )
  let linked = 0
  for (const payment of payments) {
    const candidates =
      payment.cardId !== null
        ? linkCandidate
            .array()
            .parse(
              db
                .prepare(
                  `SELECT t.id, -t.amount AS amount, t.merchant, t.description FROM transactions t
               WHERE t.account_id = ? AND t.amount < 0 AND t.recurring_id IS NULL AND t.not_recurring = 0`
                )
                .all(payment.cardId)
            )
            .filter((t) =>
              /\b(annual|membership|member)\b.*\bfee\b/i.test(
                `${t.merchant} ${t.description}`
              )
            )
        : linkCandidate
            .pick({ id: true, amount: true })
            .array()
            .parse(
              db
                .prepare(
                  `SELECT t.id, -t.amount AS amount FROM transactions t JOIN categories c ON c.id = t.category_id
               WHERE lower(t.merchant) = lower(?) AND t.amount < 0 AND c.type = 'spending'
               AND t.recurring_id IS NULL AND t.not_recurring = 0`
                )
                .all(payment.merchant)
            )
    const reference = payment.referenceAmount
    for (const candidate of candidates) {
      if (
        payment.cardId === null &&
        payment.matchMode === "near" &&
        reference &&
        !nearAmount(candidate.amount, reference)
      ) {
        continue
      }
      update.run(payment.id, candidate.id)
      linked++
    }
  }
  return linked
}

export function matchRecurring(
  payments: RecurringPayment[],
  merchant: string,
  amount: number
): { id: number; name: string } | null {
  const match = payments.find(
    (p) =>
      p.cardId === null &&
      p.merchant.toLowerCase() === merchant.toLowerCase() &&
      (p.matchMode === "any" ||
        (p.referenceAmount !== null && nearAmount(amount, p.referenceAmount)))
  )
  return match ? { id: match.id, name: match.name } : null
}
