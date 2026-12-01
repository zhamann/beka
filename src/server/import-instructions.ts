import type { DatabaseSync } from "node:sqlite"

import { CATEGORY_TYPE_DESCRIPTIONS, UNCATEGORIZED } from "@/lib/categories"

import { listAccounts } from "./accounts"
import { listCategories } from "./categories"
import { IMPORT_COLUMNS } from "./imports"
import { categorizationGuide, latestCategory } from "./transactions"

export function aiInstructions(db: DatabaseSync): string {
  const categories = listCategories(db).filter((c) => !c.hidden)
  const accounts = listAccounts(db)
  const guide = categorizationGuide(db)
  const lines = [
    "# Preparing transactions for Beka",
    "",
    "Convert bank and credit card exports into one CSV file that Beka can import.",
    "",
    "## Format",
    "",
    `The first row must be exactly: ${IMPORT_COLUMNS.join(",")}`,
    "",
    "- **date**: when the transaction posted, as YYYY-MM-DD.",
    "- **merchant**: a short, clean name for who was paid or who paid, like “Walmart” or “Club Fitness”. Use the same spelling every time; reuse the merchant names listed below.",
    "- **description**: the original text from the bank, unchanged.",
    "- **amount**: negative for money out (purchases, payments, transfers out), positive for money in (refunds, paychecks, transfers in). No currency symbol needed. Flip the sign if the bank shows purchases as positive.",
    "- **category**: exactly one of the categories below.",
    "- **account**: exactly one of the account names below, for the account the transaction is on.",
    "- **notes**: optional.",
    "",
    "Quote any value that contains a comma. One purchase can be split across categories as several rows with the same date, merchant, and description.",
    "",
    "## Rules",
    "",
    "- Moving money between the household's own accounts is Internal Transfers (or Savings Transfer, or Investment) on both sides.",
    "- Paying a credit card is Credit Card Payment on both the bank account and the card.",
    "- Payments on a loan are Loan Payment, even when the loan is the household's own account.",
    `- If you can't tell what a transaction was for, use ${UNCATEGORIZED} rather than guessing.`,
    "- Follow the history below: use the category a merchant usually gets. When a merchant's latest category differs from its most common one, the household changed its mind; use the latest.",
    "",
    "## Categories",
    "",
    ...categories.map(
      (c) => `- ${c.name}: ${CATEGORY_TYPE_DESCRIPTIONS[c.type]}`
    ),
    "",
    "## Accounts",
    "",
    ...(accounts.length
      ? accounts.map(
          (a) =>
            `- ${a.name}${[a.institution, a.last4 && `ending in ${a.last4}`].filter(Boolean).length ? ` (${[a.institution, a.last4 && `ending in ${a.last4}`].filter(Boolean).join(", ")})` : ""}`
        )
      : ["- No accounts yet. Add them in Beka first."]),
    "",
    "## How each merchant has been categorized",
    "",
    ...(guide.length
      ? guide.map((history) => {
          const used = history.categories
            .map((c) => `${c.name} ${c.count}× (last ${c.lastUsed})`)
            .join(", ")
          const latest = latestCategory(history)
          return history.categories.length > 1 &&
            latest !== history.categories[0]?.name
            ? `- ${history.merchant}: ${used}. Latest: ${latest}.`
            : `- ${history.merchant}: ${used}`
        })
      : ["- No history yet."]),
    "",
  ]
  return lines.join("\n")
}
