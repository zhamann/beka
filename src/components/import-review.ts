import { z } from "astro/zod"

import type { AccountKind } from "@/lib/accounts"
import { withReferences } from "@/lib/import-rows"
import type { Preview, PreviewRow } from "@/server/imports"

export const PAGE = 100

export const DRAFT_KEY = "beka:import-draft"

const draftSchema = z.object({
  name: z.string(),
  text: z.string(),
  overrides: z.record(z.string(), z.number()),
  accountFor: z.record(z.string(), z.number()),
  unflagged: z.array(z.number()),
  leftOut: z.array(z.number()).optional(),
  keepPossible: z.array(z.number()).optional(),
})

export type Draft = z.infer<typeof draftSchema>

export function parseDraft(saved: string | null): Draft | undefined {
  try {
    return saved ? draftSchema.safeParse(JSON.parse(saved)).data : undefined
  } catch {
    return undefined
  }
}

export function readDraft(): Draft | undefined {
  try {
    if (typeof sessionStorage === "undefined") return undefined
    return parseDraft(sessionStorage.getItem(DRAFT_KEY))
  } catch {
    return undefined
  }
}

export const NEW_KINDS: AccountKind[] = [
  "checking",
  "savings",
  "brokerage",
  "retirement",
  "hsa",
]

export const count = (n: number, noun: string) =>
  `${n.toLocaleString()} ${noun}${n === 1 ? "" : "s"}`

export const categoryHelps = (row: PreviewRow) =>
  row.errors.every((message) => message.includes("category"))

export const shownDate = (row: PreviewRow) =>
  /^\d{4}-\d{2}-\d{2}$/.test(row.date) &&
  !row.errors.some((e) => e.includes("isn't a date"))

export function toggled(lines: Set<number>, line: number, on: boolean) {
  const next = new Set(lines)
  if (on) next.add(line)
  else next.delete(line)
  return next
}

interface Named {
  id: number
  name: string
}

export interface Choices {
  overrides: Record<number, number>
  accountFor: Record<string, number>
  categories: Named[]
  accounts: Named[]
}

export function resolveRows(
  preview: Preview | undefined,
  { overrides, accountFor, categories, accounts }: Choices
): PreviewRow[] {
  return (
    preview?.rows.map((original) => {
      let row = original
      const mapped =
        row.accountId === null ? accountFor[row.account] : undefined
      if (mapped !== undefined) {
        row = {
          ...row,
          accountId: mapped,
          account: accounts.find((a) => a.id === mapped)!.name,
          errors: row.errors.filter((e) => !e.includes("account")),
        }
      }
      const override = overrides[row.line]
      if (override === undefined) return row
      const category = categories.find((c) => c.id === override)!
      return {
        ...row,
        categoryId: override,
        category: category.name,
        errors: row.errors.filter((e) => !e.includes("category")),
        usualCategory:
          row.usualCategory === category.name ? null : row.usualCategory,
      }
    }) ?? []
  )
}

const skipped = (row: PreviewRow, keepPossible: Set<number>) =>
  row.duplicate || (row.possibleDuplicate && !keepPossible.has(row.line))

export function review(
  rows: PreviewRow[],
  unknownCategories: string[],
  { leftOut, keepPossible }: { leftOut: Set<number>; keepPossible: Set<number> }
) {
  const ready = rows.filter(
    (row) => !skipped(row, keepPossible) && row.errors.length === 0
  )
  const readyDates = ready.map((row) => row.date).toSorted()
  return {
    problems: rows.filter(
      (row) => row.errors.length > 0 && !leftOut.has(row.line)
    ),
    unresolvedCategories: unknownCategories.filter((name) =>
      rows.some((row) => row.categoryId === null && row.category === name)
    ),
    duplicates: rows.filter((row) => row.duplicate && row.errors.length === 0),
    possible: rows.filter((row) => row.possibleDuplicate),
    ready,
    firstDate: readyDates[0] ?? "",
    lastDate: readyDates.at(-1) ?? "",
    moneyIn: ready.reduce((t, r) => t + Math.max(r.amount, 0), 0),
    moneyOut: ready.reduce((t, r) => t + Math.min(r.amount, 0), 0),
    flagged: rows.filter(
      (row) =>
        row.errors.length > 0 || row.usualCategory || row.possibleDuplicate
    ),
  }
}

export type Review = ReturnType<typeof review>

export const importedRows = (
  rows: PreviewRow[],
  {
    keepPossible,
    unflagged,
  }: { keepPossible: Set<number>; unflagged: Set<number> }
) =>
  rows
    .filter((row) => row.errors.length === 0 && !skipped(row, keepPossible))
    .flatMap(withReferences)
    .map((row) => ({
      date: row.date,
      merchant: row.merchant,
      description: row.description,
      amount: row.amount,
      categoryId: row.categoryId,
      accountId: row.accountId,
      notes: row.notes,
      notRecurring: unflagged.has(row.line),
    }))

export const importedMessage = (added: number, skippedCount: number) =>
  `Imported ${count(added, "transaction")}${skippedCount ? `; skipped ${count(skippedCount, "duplicate")}` : ""}`

export const importLabel = ({ problems, ready }: Review) =>
  problems.length > 0
    ? `Fix ${count(problems.length, "row")} to import`
    : ready.length === 0
      ? "Nothing new to import"
      : `Import ${count(ready.length, "transaction")}`
