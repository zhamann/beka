import { listMembers } from "@/server/household"
import type { DatabaseSync } from "node:sqlite"

import { daysBetween, today } from "@/lib/dates"
import { type DebtOrder } from "@/lib/loans"
import { listAccounts } from "@/server/accounts"
import { listCards } from "@/server/cards"
import { freshnessRules } from "@/server/settings"
import { rankDebts } from "@/server/loans"

export function loansView(db: DatabaseSync, url: URL, on = today()) {
  const accountsById = new Map(listAccounts(db).map((a) => [a.id, a]))
  const paidInFull = listCards(db)
    .filter((card) => !card.carriesBalance)
    .reduce((sum, card) => sum + (card.balance?.amount ?? 0), 0)
  const rules = freshnessRules(db)
  const stale = (asOf: string | null) =>
    rules.balances &&
    (asOf === null || daysBetween(asOf, on) > rules.balanceDays)
  const order: DebtOrder =
    url.searchParams.get("order") === "balance" ? "balance" : "rate"
  const debts = rankDebts(db, order)
  const sum = (pick: (d: (typeof debts)[number]) => number | null) =>
    debts.reduce((total, debt) => total + (pick(debt) ?? 0), 0)
  const orders: { value: DebtOrder; label: string }[] = [
    { value: "rate", label: "Highest rate" },
    { value: "balance", label: "Smallest balance" },
  ]
  const members = listMembers(db)
  return { accountsById, paidInFull, stale, order, debts, sum, orders, members }
}
