import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { daysBetween, today } from "@/lib/dates"

import type { Deposit } from "./income"

export const MATCH_DAYS = 3

const count = z.object({ n: z.number() })
const candidate = z.object({
  id: z.number(),
  date: z.string(),
  amount: z.number(),
  merchant: z.string(),
  description: z.string(),
})

export type DepositCheck =
  | {
      status: "matched"
      transactionId: number
      date: string
      amount: number
      difference: number
    }
  | { status: "missing" }
  | { status: "unknown" }
  | { status: "upcoming" }

function nameWords(name: string): string[] {
  return name
    .toLowerCase()
    .split(/[^a-z0-9]+/)
    .filter((word) => word.length >= 4)
}

const payer = (deposit: Deposit) =>
  deposit.source.kind === "job" ? deposit.source.employer : deposit.source.name

export function checkDeposits(
  db: DatabaseSync,
  deposits: Deposit[],
  on = today()
): DepositCheck[] {
  const coverage = db.prepare(
    "SELECT count(*) AS n FROM transactions WHERE account_id = ? AND (SELECT min(date) FROM transactions WHERE account_id = ?) <= ? AND (SELECT max(date) FROM transactions WHERE account_id = ?) >= ?"
  )
  const candidates = db.prepare(
    `SELECT t.id, t.date, t.amount, t.merchant, t.description FROM transactions t
     JOIN categories c ON c.id = t.category_id
     WHERE t.account_id = ? AND c.type = 'income' AND t.amount > 0
     AND t.date BETWEEN date(?, '-${MATCH_DAYS} days') AND date(?, '+${MATCH_DAYS} days')`
  )

  const checks: DepositCheck[] = []
  const pairs: {
    index: number
    row: { id: number; date: string; amount: number }
    expected: number
    named: boolean
    off: number
    days: number
  }[] = []
  const payerWords = new Map(
    deposits.map((d) => [payer(d), nameWords(payer(d))])
  )
  deposits.forEach((deposit, index) => {
    if (deposit.date > on) return (checks[index] = { status: "upcoming" })
    const main = deposit.parts[0]
    if (!main?.accountId) return (checks[index] = { status: "unknown" })
    const { n } = count.parse(
      coverage.get(
        main.accountId,
        main.accountId,
        deposit.date,
        main.accountId,
        deposit.date
      )
    )
    if (n === 0) return (checks[index] = { status: "unknown" })
    checks[index] = { status: "missing" }
    const words = payerWords.get(payer(deposit)) ?? []
    const others = [...payerWords]
      .filter(([name]) => name !== payer(deposit))
      .flatMap(([, w]) => w)
      .filter((word) => !words.includes(word))
    const rows = candidate
      .array()
      .parse(candidates.all(main.accountId, deposit.date, deposit.date))
    for (const row of rows) {
      const off = Math.abs(row.amount - main.amount)
      const text = `${row.merchant} ${row.description}`.toLowerCase()
      const named = words.some((word) => text.includes(word))
      if (!named && others.some((word) => text.includes(word))) continue
      if (!named && off > main.amount / 2) continue
      pairs.push({
        index,
        row,
        expected: main.amount,
        named,
        off,
        days: Math.abs(daysBetween(row.date, deposit.date)),
      })
    }
  })

  const best = pairs.toSorted(
    (a, b) =>
      Number(b.named) - Number(a.named) || a.off - b.off || a.days - b.days
  )
  const used = new Set<number>()
  for (const { index, row, expected } of best) {
    if (checks[index]?.status !== "missing" || used.has(row.id)) continue
    used.add(row.id)
    checks[index] = {
      status: "matched",
      transactionId: row.id,
      date: row.date,
      amount: row.amount,
      difference: row.amount - expected,
    }
  }
  return checks
}
