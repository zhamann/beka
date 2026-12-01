import type { DatabaseSync } from "node:sqlite"

import { today } from "@/lib/dates"
import { formatMoney } from "@/lib/money"
import { monthAbbreviation } from "@/lib/months"
import {
  firstTransactionMonth,
  shiftMonth,
  spendingTable,
} from "@/server/spending"

const money = (cents: number | undefined) =>
  cents ? formatMoney(cents, { whole: true }) : "—"

const headerMonth = (month: string, index: number) =>
  index === 0 || month.endsWith("-01")
    ? `${monthAbbreviation(month)} '${month.slice(2, 4)}`
    : monthAbbreviation(month)

export function spendingView(db: DatabaseSync, url: URL, on = today()) {
  const params = url.searchParams
  const thisMonth = on.slice(0, 7)
  const thisYear = Number(thisMonth.slice(0, 4))
  const first = firstTransactionMonth(db)
  const yearParam = Number(params.get("year"))
  const year =
    Number.isInteger(yearParam) && yearParam >= 2000 && yearParam <= thisYear
      ? yearParam
      : null
  const includeRecurring = params.get("recurring") === "1"
  const from = year ? `${year}-01` : shiftMonth(thisMonth, -12)
  const to = year ? `${year}-12` : thisMonth
  const table = spendingTable(db, { from, to, includeRecurring, on })
  const columns = table.current
    ? [...table.months, table.current]
    : table.months
  const years = first
    ? Array.from(
        { length: thisYear - Number(first.slice(0, 4)) + 1 },
        (_, i) => thisYear - i
      )
    : []
  const mobileMonth =
    columns.find((month) => month === params.get("m")) ??
    table.months.at(-1) ??
    thisMonth

  const link = (changes: Record<string, string | null>) => {
    const next = new URLSearchParams(params)
    for (const [key, value] of Object.entries(changes)) {
      if (value === null) next.delete(key)
      else next.set(key, value)
    }
    next.delete("m")
    const query = next.toString()
    return query ? `/spending?${query}` : "/spending"
  }
  const recurringParam = includeRecurring ? "" : "&recurring=exclude"
  const cellLink = (categoryId: number, month: string) =>
    `/transactions?category=${categoryId}&month=${month}${recurringParam}`
  const averageLink = (categoryId: number) =>
    table.months.length
      ? `/transactions?category=${categoryId}&from=${table.months[0]}&to=${table.months.at(-1)}${recurringParam}`
      : `/transactions?category=${categoryId}${recurringParam}`
  const ranked = table.categories.filter((category) => category.average > 0)
  const share = (cents: number) => {
    if (table.average <= 0) return ""
    const percent = Math.round((cents / table.average) * 100)
    return percent < 1 ? "under 1%" : `${percent}%`
  }
  const ranges = [
    {
      label: "Last 12 months",
      href: link({ year: null }),
      current: year === null,
    },
    ...years.map((y) => ({
      label: String(y),
      href: link({ year: String(y) }),
      current: year === y,
    })),
  ]
  return {
    first,
    includeRecurring,
    table,
    columns,
    mobileMonth,
    link,
    cellLink,
    averageLink,
    money,
    headerMonth,
    ranked,
    share,
    ranges,
  }
}
