import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { daysBetween, today } from "@/lib/dates"
import { FREQUENCIES, INTERVALS, type Frequency } from "@/lib/recurring"

import { transaction } from "./database"
import {
  chargeRow,
  nearAmount,
  recurringRow,
  selectRecurring,
  type Charge,
  type RecurringRow,
} from "./recurring"

const spendingCharge = z.object({
  merchant: z.string(),
  date: z.string(),
  amount: z.number(),
})

export const median = (values: number[]) => {
  const sorted = values.toSorted((a, b) => a - b)
  const middle = Math.floor(sorted.length / 2)
  const upper = sorted[middle] ?? 0
  return sorted.length % 2
    ? upper
    : Math.round(((sorted[middle - 1] ?? upper) + upper) / 2)
}

function gapsInDays(dates: string[]): number[] {
  const [first, ...rest] = dates
  if (!first) return []
  let previous = first
  return rest.map((date) => {
    const gap = daysBetween(previous, date)
    previous = date
    return gap
  })
}

export function detectFrequency(dates: string[]): Frequency | null {
  const sorted = dates.toSorted()
  if (sorted.length < 2) return null
  const gaps = gapsInDays(sorted)
  for (const frequency of FREQUENCIES) {
    const { days, tolerance } = INTERVALS[frequency]
    const minimum = frequency === "semiannual" || frequency === "yearly" ? 2 : 3
    if (sorted.length < minimum) continue
    const fitting = gaps.filter(
      (gap) => Math.abs(gap - days) <= tolerance
    ).length
    if (fitting / gaps.length >= 0.75) return frequency
  }
  return null
}

interface Candidate {
  merchant: string
  frequency: Frequency
  matchMode: "any" | "near"
  referenceAmount: number
  lastDate: string
  count: number
}

interface ChargeGroup {
  items: z.infer<typeof spendingCharge>[]
  matchMode: "any" | "near"
  frequency: Frequency | null
}

function clusterByAmount<T extends { amount: number }>(items: T[]): T[][] {
  const sorted = items.toSorted((a, b) => a.amount - b.amount)
  const clusters: T[][] = []
  for (const item of sorted) {
    const cluster = clusters.at(-1)
    if (
      cluster &&
      nearAmount(item.amount, median(cluster.map((c) => c.amount)))
    )
      cluster.push(item)
    else clusters.push([item])
  }
  return clusters
}

export function findCandidates(db: DatabaseSync, on = today()): Candidate[] {
  const rows = spendingCharge.array().parse(
    db
      .prepare(
        `SELECT t.merchant, t.date, -t.amount AS amount FROM transactions t
       JOIN categories c ON c.id = t.category_id
       WHERE t.amount < 0 AND c.type = 'spending' AND t.recurring_id IS NULL AND t.not_recurring = 0
       ORDER BY t.date`
      )
      .all()
  )
  const known = recurringRow
    .array()
    .parse(db.prepare(`${selectRecurring} WHERE card_id IS NULL`).all())
  const byMerchant = new Map<string, typeof rows>()
  for (const row of rows) {
    const key = row.merchant.toLowerCase()
    byMerchant.set(key, [...(byMerchant.get(key) ?? []), row])
  }

  const candidates: Candidate[] = []
  for (const [key, merchantRows] of byMerchant) {
    const covered = (amount: number) =>
      known.some(
        (k) =>
          k.merchant.toLowerCase() === key &&
          (k.matchMode === "any" ||
            (k.referenceAmount !== null &&
              nearAmount(amount, k.referenceAmount)))
      )
    const dates = merchantRows.map((r) => r.date)
    const any = detectFrequency(dates)
    const onePerPeriod =
      any !== null &&
      gapsInDays(dates).every((gap) => gap >= INTERVALS[any].days / 2)
    const groups: ChargeGroup[] =
      any && onePerPeriod
        ? [{ items: merchantRows, matchMode: "any", frequency: any }]
        : clusterByAmount(merchantRows).map((items): ChargeGroup => ({
            items,
            matchMode: "near",
            frequency: detectFrequency(items.map((i) => i.date)),
          }))
    for (const group of groups) {
      if (!group.frequency) continue
      const rare =
        group.frequency === "yearly" || group.frequency === "semiannual"
      if (
        rare &&
        group.matchMode === "near" &&
        group.items.length < merchantRows.length * 0.6
      )
        continue
      const reference = median(group.items.map((i) => i.amount))
      if (covered(reference)) continue
      const [first] = group.items
      const last = group.items.at(-1)
      if (!first || !last) continue
      const lastDate = last.date
      const { days, tolerance } = INTERVALS[group.frequency]
      if (daysBetween(lastDate, on) > 2 * days + tolerance) continue
      candidates.push({
        merchant: first.merchant,
        frequency: group.frequency,
        matchMode: group.matchMode,
        referenceAmount: reference,
        lastDate,
        count: group.items.length,
      })
    }
  }
  return candidates
}

export function suggestRecurring(db: DatabaseSync, on = today()): number {
  return transaction(db, () => {
    const candidates = findCandidates(db, on)
    const insert = db.prepare(
      `INSERT INTO recurring (merchant, name, frequency, match_mode, reference_amount, amount_mode, status, created_at)
       VALUES (?, ?, ?, ?, ?, ?, 'suggested', ?)`
    )
    for (const candidate of candidates) {
      insert.run(
        candidate.merchant,
        candidate.merchant,
        candidate.frequency,
        candidate.matchMode,
        candidate.referenceAmount,
        candidate.matchMode === "any" ? "average" : "latest",
        new Date().toISOString()
      )
    }
    return candidates.length
  })
}

export function suggestionCharges(
  db: DatabaseSync,
  payment: RecurringRow
): Charge[] {
  const rows = chargeRow.array().parse(
    db
      .prepare(
        `SELECT t.id, t.date, -t.amount AS amount, t.account_id AS accountId, a.name AS accountName,
       c.name AS categoryName FROM transactions t
       JOIN accounts a ON a.id = t.account_id JOIN categories c ON c.id = t.category_id
       WHERE lower(t.merchant) = lower(?) AND t.amount < 0 AND c.type = 'spending'
       AND t.recurring_id IS NULL AND t.not_recurring = 0 ORDER BY t.date DESC`
      )
      .all(payment.merchant)
  )
  const reference = payment.referenceAmount
  return payment.matchMode === "near" && reference
    ? rows.filter((r) => nearAmount(r.amount, reference))
    : rows
}
