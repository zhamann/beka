import type { DatabaseSync } from "node:sqlite"

import { categoryFill } from "@/lib/categories"
import { today } from "@/lib/dates"
import { formatMoney } from "@/lib/money"
import { listAccounts } from "@/server/accounts"
import { dashboard } from "@/server/dashboard"
import { type Reminder } from "@/server/freshness"
import { listMembers } from "@/server/household"
import { listRecurring } from "@/server/recurring"
import {
  dashboardMonth,
  firstTransactionMonth,
  shiftMonth,
  spendingPace,
  spendingTable,
} from "@/server/spending"

const fill = (spent: number, average: number) =>
  average > 0 ? Math.min(spent / average, 1) : spent > 0 ? 1 : 0

const whole = (cents: number) => formatMoney(cents, { whole: true })

const STANDING_LABEL = {
  over: "Over average",
  ahead: "Spending faster than usual",
  ok: "",
}

const ACTION: Record<Reminder["kind"], string> = {
  balance: "Update balance",
  transactions: "Import",
  uncategorized: "Categorize",
  "recurring-suggestions": "Review",
  "recurring-overdue": "Review",
  "rotating-categories": "Add categories",
  "tax-tables": "Details",
}

export function dashboardView(db: DatabaseSync, url: URL, on = today()) {
  const data = dashboard(db, on)
  const hasMembers = listMembers(db).length > 0
  const started =
    hasMembers &&
    (data.income > 0 || data.spend > 0 || data.netWorth.assets > 0)
  const payments = listRecurring(db, { on }).length
  const steps = [
    {
      label: "Add the people in your household",
      detail: "Income and accounts belong to someone.",
      href: "/settings#household",
      action: "Add people",
      done: hasMembers,
    },
    {
      label: "Add income",
      detail: "Each job's pay, or other income like a pension.",
      href: "/income",
      action: "Add income",
      done: data.income > 0,
    },
    {
      label: "Add accounts",
      detail: "Checking, savings, investments, and property.",
      href: "/accounts",
      action: "Add accounts",
      done: listAccounts(db).length > 0,
    },
    {
      label: "Import transactions",
      detail: "A month or more from your bank and cards.",
      href: "/import",
      action: "Import",
      done: firstTransactionMonth(db) !== null,
    },
  ]
  const nextStep = steps.find((step) => !step.done)
  const share = (cents: number) =>
    data.income > 0 ? `${Math.round((cents / data.income) * 100)}%` : null

  const view = dashboardMonth(db, url.searchParams.get("month"), on)
  const shown = view.month
  const monthHref = (month: string) =>
    month === on.slice(0, 7) ? "/" : `/?month=${month}`
  const lastComplete = shiftMonth(shown, -1)
  const first = firstTransactionMonth(db)
  const windowStart = shiftMonth(lastComplete, -11)
  const month = spendingTable(db, {
    from: first && first > windowStart ? first : windowStart,
    to: shown,
    on: view.on,
  })
  const paceData = spendingPace(db, view.on)
  const pace = paceData.day / paceData.days
  const spentSoFar = (byMonth: Record<string, number>) => byMonth[shown] ?? 0
  const ranked = month.categories.toSorted(
    (a, b) =>
      Math.max(b.average, spentSoFar(b.byMonth)) -
      Math.max(a.average, spentSoFar(a.byMonth))
  )
  const top = ranked.slice(0, 6)
  const rest = ranked.slice(6)
  const rows = [
    ...top.map((c) => ({
      name: c.name,
      fill: categoryFill(c.color),
      href: `/transactions?category=${c.id}&month=${shown}&recurring=exclude`,
      spent: spentSoFar(c.byMonth),
      average: c.average,
    })),
    ...(rest.length
      ? [
          {
            name: "Everything else",
            fill: "bg-muted-foreground",
            href: `/transactions?categories=${rest.map((c) => c.id).join(",")}&month=${shown}&recurring=exclude`,
            spent: rest.reduce((sum, c) => sum + spentSoFar(c.byMonth), 0),
            average: rest.reduce((sum, c) => sum + c.average, 0),
          },
        ]
      : []),
  ]
  const totalSpent = month.totals[shown] ?? 0
  const standing = (spent: number, average: number) =>
    average <= 0
      ? "ok"
      : spent > average
        ? "over"
        : spent > average * pace
          ? "ahead"
          : "ok"
  const usualByNow = paceData.usual[paceData.day - 1]
  const gap = usualByNow === undefined ? null : usualByNow - totalSpent
  const paceNote = (spent: number, average: number) =>
    average <= 0
      ? ""
      : spent > average
        ? ", over the average"
        : spent > average * pace
          ? ", spending faster than usual"
          : view.current
            ? ", within an even pace"
            : ", within the average"

  return {
    data,
    started,
    payments,
    steps,
    nextStep,
    share,
    view,
    shown,
    monthHref,
    month,
    paceData,
    pace,
    rows,
    totalSpent,
    fill,
    whole,
    standing,
    STANDING_LABEL,
    gap,
    paceNote,
    ACTION,
  }
}
