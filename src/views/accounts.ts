import type { DatabaseSync } from "node:sqlite"

import { DEBT_KINDS } from "@/lib/accounts"
import { listAccounts, netWorth } from "@/server/accounts"
import { freshnessRules } from "@/server/settings"
import { listMembers } from "@/server/household"

export function accountsView(db: DatabaseSync) {
  const rules = freshnessRules(db)
  const members = listMembers(db)
  const accounts = listAccounts(db)
  const worth = netWorth(db)
  const debtAccounts = accounts.filter((a) => DEBT_KINDS.includes(a.kind))
  const owed = (kind: "loan" | "credit_card") =>
    debtAccounts
      .filter((a) => a.kind === kind)
      .reduce((sum, a) => sum + (a.balance?.amount ?? 0), 0)
  const debtLines = [
    {
      label: "Loans",
      href: "/loans",
      count: debtAccounts.filter((a) => a.kind === "loan").length,
      amount: owed("loan"),
    },
    {
      label: "Credit cards",
      href: "/cards",
      count: debtAccounts.filter((a) => a.kind === "credit_card").length,
      amount: owed("credit_card"),
    },
  ].filter((line) => line.count > 0)
  const archived = listAccounts(db, { archived: true }).filter(
    (account) => !DEBT_KINDS.includes(account.kind)
  )
  return { rules, members, accounts, worth, debtLines, archived }
}
