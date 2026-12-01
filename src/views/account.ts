import type { DatabaseSync } from "node:sqlite"

import { ACCOUNT_GROUPS, staleAfterDays } from "@/lib/accounts"
import { daysBetween, today } from "@/lib/dates"
import { formatMoney } from "@/lib/money"
import { balanceHistory, getAccount } from "@/server/accounts"
import { getCard, listRewardCategories } from "@/server/cards"
import { BekaError } from "@/server/errors"
import { listMembers } from "@/server/household"
import { getLoan } from "@/server/loans"
import { parseId } from "@/server/params"
import { freshnessRules } from "@/server/settings"
import { listTransactions } from "@/server/transactions"

const signed = (cents: number) =>
  cents > 0 ? `+${formatMoney(cents)}` : formatMoney(cents)

function findAccount(db: DatabaseSync, id: number | undefined) {
  if (id === undefined) return undefined
  try {
    return getAccount(db, id)
  } catch (error) {
    if (error instanceof BekaError) return undefined
    throw error
  }
}

export function accountView(
  db: DatabaseSync,
  idParam: string | undefined,
  on = today()
) {
  const account = findAccount(db, parseId(idParam))
  if (!account) return undefined
  const loan = account.kind === "loan" ? getLoan(db, account.id) : undefined
  const card =
    account.kind === "credit_card" ? getCard(db, account.id) : undefined
  const kinds = ACCOUNT_GROUPS.find((g) => g.kinds.includes(account.kind))
    ?.kinds ?? [account.kind]
  const parent = loan
    ? { label: "Loans", href: "/loans" }
    : card
      ? { label: "Cards", href: "/cards" }
      : { label: "Accounts", href: "/accounts" }
  const history = balanceHistory(db, account.id)
  const [latest, previous] = history
  const rules = freshnessRules(db)
  const stale =
    rules.balances &&
    latest !== undefined &&
    daysBetween(latest.asOf, on) >
      staleAfterDays(account.kind, rules.balanceDays)
  return {
    account,
    loan,
    card,
    kinds,
    parent,
    history,
    latest,
    previous,
    recent: listTransactions(db, { accountId: account.id }),
    stale,
    signed,
    members: listMembers(db),
    rewardCategories: card ? listRewardCategories(db) : undefined,
  }
}
