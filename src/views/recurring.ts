import type { DatabaseSync } from "node:sqlite"

import { today } from "@/lib/dates"

import { toneAt } from "@/lib/parts"

import { categoryFill } from "@/lib/categories"
import { listAccounts } from "@/server/accounts"
import { listCategories } from "@/server/categories"
import { listRecurring } from "@/server/recurring"
import { suggestionCharges } from "@/server/recurring-detection"

const lastWord = (name: string) => name.split(" ").at(-1)

const leadingWords = (name: string) =>
  name.includes(" ") ? `${name.slice(0, name.lastIndexOf(" "))} ` : ""

export function recurringView(db: DatabaseSync, on = today()) {
  const active = listRecurring(db, { on }).toSorted(
    (a, b) => b.monthly - a.monthly || a.name.localeCompare(b.name)
  )
  const suggested = listRecurring(db, { statuses: ["suggested"], on }).map(
    (payment) => ({
      payment,
      charges: suggestionCharges(db, payment),
    })
  )
  const ended = listRecurring(db, { statuses: ["ended"], on })
  const overdue = active.filter((p) => p.overdue)
  const total = active.reduce((sum, p) => sum + p.monthly, 0)
  const categories = listCategories(db)
  const totals = new Map<string, number>()
  for (const p of active) {
    const name = p.categoryName ?? "Other"
    totals.set(name, (totals.get(name) ?? 0) + p.monthly)
  }
  const ranked = [...totals].toSorted((a, b) => b[1] - a[1])
  const colorOf = new Map(categories.map((c) => [c.name, c.color]))
  const usedColors = new Set<number>()
  const fillFor = (label: string) => {
    if (label === "Everything else") return "bg-muted-foreground"
    const color = colorOf.get(label)
    if (color === undefined || usedColors.has(color)) return undefined
    usedColors.add(color)
    return categoryFill(color)
  }
  const shown = ranked
    .slice(0, 3)
    .filter(([, amount], index) => index === 0 || amount >= total * 0.03)
  const folded = ranked.slice(shown.length)
  const byCategory = [
    ...shown,
    ...(folded.length
      ? [["Everything else", folded.reduce((t, [, n]) => t + n, 0)] as const]
      : []),
  ].map(([label, amount], index) => ({
    label,
    amount,
    tone: toneAt(index),
    fill: fillFor(label),
  }))
  const accounts = listAccounts(db)
  return {
    active,
    suggested,
    ended,
    overdue,
    total,
    categories,
    lastWord,
    leadingWords,
    byCategory,
    accounts,
  }
}
