import type { DatabaseSync } from "node:sqlite"

import { listAccounts } from "@/server/accounts"

import { formatMonth } from "@/lib/months"
import { listCategories } from "@/server/categories"
import { parseId } from "@/server/params"
import { listRecurring } from "@/server/recurring"
import {
  listTransactions,
  TRANSACTION_PAGE_SIZE,
  transactionMonths,
} from "@/server/transactions"

export function transactionsView(db: DatabaseSync, url: URL) {
  const params = url.searchParams
  const monthParam = (name: string) =>
    /^\d{4}-\d{2}$/.test(params.get(name) ?? "") ? params.get(name)! : undefined
  const month = monthParam("month")
  const from = monthParam("from")
  const to = monthParam("to")
  const excludeRecurring = params.get("recurring") === "exclude"
  const filter = {
    search: params.get("q") ?? undefined,
    accountId: parseId(params.get("account")),
    categoryId: parseId(params.get("category")),
    month,
    from,
    to,
    excludeRecurring: excludeRecurring || undefined,
    recurringId: parseId(params.get("payment")),
    categoryIds: (params.get("categories") ?? "")
      .split(",")
      .map((value) => parseId(value))
      .filter((value): value is number => value !== undefined),
  }
  const page = parseId(params.get("page")) ?? 1
  const { transactions, total, sum } = listTransactions(db, filter, page)
  const accounts = [
    ...listAccounts(db),
    ...listAccounts(db, { archived: true }),
  ]
  const categories = listCategories(db)
  const months = transactionMonths(db)
  const pages = Math.ceil(total / TRANSACTION_PAGE_SIZE)
  const pageLink = (n: number) => {
    const next = new URLSearchParams(params)
    next.set("page", String(n))
    return `/transactions?${next}`
  }
  const filtered = Object.values(filter).some(
    (value) =>
      value !== undefined &&
      value !== "" &&
      !(Array.isArray(value) && value.length === 0)
  )
  const recurringOptions = listRecurring(db).map(({ id, name }) => ({
    id,
    name,
  }))
  const firstShown = (page - 1) * TRANSACTION_PAGE_SIZE + 1
  const lastShown = Math.min(page * TRANSACTION_PAGE_SIZE, total)

  const hidden: Record<string, string> = {}
  if (from) hidden.from = from
  if (to) hidden.to = to
  if (excludeRecurring) hidden.recurring = "exclude"
  if (filter.recurringId !== undefined)
    hidden.payment = String(filter.recurringId)
  if (filter.categoryIds.length)
    hidden.categories = filter.categoryIds.join(",")
  const payment = listRecurring(db, {
    statuses: ["active", "ended", "suggested"],
  }).find((p) => p.id === filter.recurringId)
  const scope = [
    from && to
      ? `${formatMonth(from, "long")} to ${formatMonth(to, "long")}`
      : from
        ? `from ${formatMonth(from, "long")}`
        : to && `through ${formatMonth(to, "long")}`,
    excludeRecurring && "recurring payments left out, as on Spending",
    payment && `charges for ${payment.name}`,
    filter.categoryIds.length > 0 &&
      `${filter.categoryIds.length} smaller categories`,
  ].filter(Boolean)
  const without = (...names: string[]) => {
    const next = new URLSearchParams(params)
    for (const name of [...names, "page"]) next.delete(name)
    const query = next.toString()
    return query ? `/transactions?${query}` : "/transactions"
  }
  const count = `${total.toLocaleString()} transaction${total === 1 ? "" : "s"}`
  const everything = filtered ? listTransactions(db, {}, 1).total : total
  return {
    month,
    filter,
    page,
    transactions,
    total,
    sum,
    accounts,
    categories,
    months,
    pages,
    pageLink,
    filtered,
    recurringOptions,
    firstShown,
    lastShown,
    hidden,
    scope,
    without,
    count,
    everything,
  }
}
