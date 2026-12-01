import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { today } from "@/lib/dates"
import { firstDayOf } from "@/lib/months"

export function shiftMonth(month: string, offset: number): string {
  const date = firstDayOf(month)
  date.setMonth(date.getMonth() + offset)
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}`
}

export function monthsBetween(from: string, to: string): string[] {
  const months: string[] = []
  for (let month = from; month <= to; month = shiftMonth(month, 1))
    months.push(month)
  return months
}

export interface SpendingTable {
  months: string[]
  current: string | null
  categories: {
    id: number
    name: string
    color: number
    byMonth: Record<string, number>
    average: number
  }[]
  totals: Record<string, number>
  average: number
}

const categoryMonthSpend = z.object({
  id: z.number(),
  name: z.string(),
  color: z.number(),
  month: z.string(),
  spent: z.number(),
})

const firstDate = z.object({ first: z.string().nullable() })

const dateSpend = z.object({ date: z.string(), spent: z.number() })

export function spendingTable(
  db: DatabaseSync,
  {
    from,
    to,
    includeRecurring = false,
    on = today(),
  }: { from: string; to: string; includeRecurring?: boolean; on?: string }
): SpendingTable {
  const thisMonth = on.slice(0, 7)
  const lastComplete = shiftMonth(thisMonth, -1)
  const months = monthsBetween(from, to < thisMonth ? to : lastComplete)
  const current = to >= thisMonth && from <= thisMonth ? thisMonth : null
  const shown = current ? [...months, current] : months
  const [firstShown] = shown
  const lastShown = shown.at(-1)
  const rows =
    firstShown && lastShown
      ? categoryMonthSpend.array().parse(
          db
            .prepare(
              `SELECT c.id, c.name, c.color, substr(t.date, 1, 7) AS month, -sum(t.amount) AS spent
           FROM transactions t JOIN categories c ON c.id = t.category_id
           WHERE c.type = 'spending' AND t.date >= ? AND t.date < ?
           ${includeRecurring ? "" : "AND t.recurring_id IS NULL"}
           GROUP BY c.id, month`
            )
            .all(`${firstShown}-01`, `${shiftMonth(lastShown, 1)}-01`)
        )
      : []

  const byCategory = new Map<number, SpendingTable["categories"][number]>()
  const totals: Record<string, number> = Object.fromEntries(
    shown.map((m) => [m, 0])
  )
  for (const row of rows) {
    const category = byCategory.get(row.id) ?? {
      id: row.id,
      name: row.name,
      color: row.color,
      byMonth: {},
      average: 0,
    }
    category.byMonth[row.month] = row.spent
    byCategory.set(row.id, category)
    totals[row.month] = (totals[row.month] ?? 0) + row.spent
  }
  const averageOf = (byMonth: Record<string, number>) =>
    months.length
      ? Math.round(
          months.reduce((sum, m) => sum + (byMonth[m] ?? 0), 0) / months.length
        )
      : 0
  const categories = [...byCategory.values()]
    .map((category) =>
      Object.assign(category, { average: averageOf(category.byMonth) })
    )
    .filter((category) => shown.some((m) => category.byMonth[m]))
    .toSorted((a, b) => b.average - a.average || a.name.localeCompare(b.name))
  return { months, current, categories, totals, average: averageOf(totals) }
}

export function firstTransactionMonth(db: DatabaseSync): string | null {
  const { first } = firstDate.parse(
    db.prepare("SELECT min(date) AS first FROM transactions").get()
  )
  return first?.slice(0, 7) ?? null
}

export function averageSpend(
  db: DatabaseSync,
  on = today()
): { average: number; months: number } {
  const first = firstTransactionMonth(db)
  const lastComplete = shiftMonth(on.slice(0, 7), -1)
  if (!first || first > lastComplete) return { average: 0, months: 0 }
  const start = shiftMonth(lastComplete, -11)
  const table = spendingTable(db, {
    from: first > start ? first : start,
    to: lastComplete,
    on,
  })
  return { average: table.average, months: table.months.length }
}

export interface SpendingPace {
  month: string
  day: number
  days: number
  spent: number[]
  usual: number[]
  months: number
}

const daysIn = (month: string) =>
  new Date(Number(month.slice(0, 4)), Number(month.slice(5, 7)), 0).getDate()

export function spendingPace(db: DatabaseSync, on = today()): SpendingPace {
  const month = on.slice(0, 7)
  const day = Number(on.slice(8, 10))
  const days = daysIn(month)
  const first = firstTransactionMonth(db)
  const lastComplete = shiftMonth(month, -1)
  const start = shiftMonth(lastComplete, -11)
  const complete =
    first && first <= lastComplete
      ? monthsBetween(first > start ? first : start, lastComplete)
      : []
  const byDate = new Map(
    dateSpend
      .array()
      .parse(
        db
          .prepare(
            `SELECT t.date, -sum(t.amount) AS spent
           FROM transactions t JOIN categories c ON c.id = t.category_id
           WHERE c.type = 'spending' AND t.recurring_id IS NULL
             AND t.date >= ? AND t.date <= ?
           GROUP BY t.date`
          )
          .all(`${complete[0] ?? month}-01`, on)
      )
      .map((row) => [row.date, row.spent])
  )
  const running = (of: string, through: number) => {
    let total = 0
    return Array.from({ length: through }, (_, index) => {
      total += byDate.get(`${of}-${String(index + 1).padStart(2, "0")}`) ?? 0
      return total
    })
  }
  const past = complete.map((m) => running(m, daysIn(m)))
  const usual = past.length
    ? Array.from({ length: days }, (_, index) =>
        Math.round(
          past.reduce(
            (sum, m) =>
              sum +
              (m[
                index === days - 1
                  ? m.length - 1
                  : Math.min(index, m.length - 1)
              ] ?? 0),
            0
          ) / past.length
        )
      )
    : []
  return {
    month,
    day,
    days,
    spent: running(month, day),
    usual,
    months: past.length,
  }
}

export interface DashboardMonth {
  month: string
  on: string
  current: boolean
  previous: string | null
  next: string | null
}

export function dashboardMonth(
  db: DatabaseSync,
  param: string | null | undefined,
  on = today()
): DashboardMonth {
  const thisMonth = on.slice(0, 7)
  const first = firstTransactionMonth(db) ?? thisMonth
  const earliest = first < thisMonth ? first : thisMonth
  const month =
    param && /^\d{4}-(0[1-9]|1[0-2])$/.test(param) && param >= earliest
      ? param < thisMonth
        ? param
        : thisMonth
      : thisMonth
  const current = month === thisMonth
  return {
    month,
    on: current ? on : `${month}-${String(daysIn(month)).padStart(2, "0")}`,
    current,
    previous: month > earliest ? shiftMonth(month, -1) : null,
    next: current ? null : shiftMonth(month, 1),
  }
}
