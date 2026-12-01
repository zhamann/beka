import type { DatabaseSync } from "node:sqlite"
import { beforeEach, describe, expect, it } from "vitest"

import { createAccount } from "@/server/accounts"
import { createCategory, listCategories } from "@/server/categories"
import { openDatabase } from "@/server/database"
import { importTransactions, previewImport } from "@/server/imports"

import {
  categoryHelps,
  importedMessage,
  importedRows,
  importLabel,
  parseDraft,
  resolveRows,
  review,
  shownDate,
  toggled,
} from "./import-review"

let db: DatabaseSync
let checkingId: number
let savingsId: number
beforeEach(() => {
  db = openDatabase(":memory:")
  const account = (name: string, kind: "checking" | "savings") =>
    createAccount(db, {
      name,
      kind,
      subtype: "",
      institution: "",
      last4: "",
      ownerId: null,
      notes: "",
    }).id
  checkingId = account("Checking", "checking")
  savingsId = account("Savings", "savings")
})

const csv = (...lines: string[]) =>
  ["date,merchant,description,amount,category,account,notes", ...lines].join(
    "\n"
  )

const choices = (
  overrides: Record<number, number> = {},
  accountFor: Record<string, number> = {}
) => ({
  overrides,
  accountFor,
  categories: listCategories(db),
  accounts: [
    { id: checkingId, name: "Checking" },
    { id: savingsId, name: "Savings" },
  ],
})

const none = { leftOut: new Set<number>(), keepPossible: new Set<number>() }

describe("reviewing an import", () => {
  it("fixes rows with the account and category someone picked", () => {
    const preview = previewImport(
      db,
      csv(
        "2026-10-05,Walmart,WALMART,-42.10,Groceries,Joint,",
        "2026-10-06,Peacock,PEACOCK,-9.99,Streaming,Checking,"
      )
    )
    const before = review(
      resolveRows(preview, choices()),
      preview.unknownCategories,
      none
    )
    expect(before.problems).toHaveLength(2)
    expect(before.unresolvedCategories).toEqual(["Streaming"])
    expect(importLabel(before)).toBe("Fix 2 rows to import")

    const groceries = listCategories(db).find((c) => c.name === "Groceries")!
    const rows = resolveRows(
      preview,
      choices({ 3: groceries.id }, { Joint: savingsId })
    )
    expect(rows.map((row) => [row.account, row.category, row.errors])).toEqual([
      ["Savings", "Groceries", []],
      ["Checking", "Groceries", []],
    ])
    const after = review(rows, preview.unknownCategories, none)
    expect(after).toMatchObject({
      unresolvedCategories: [],
      firstDate: "2026-10-05",
      lastDate: "2026-10-06",
      moneyIn: 0,
      moneyOut: -52_09,
    })
    expect(importLabel(after)).toBe("Import 2 transactions")
    expect(
      importedRows(rows, { keepPossible: new Set(), unflagged: new Set([2]) })
    ).toEqual([
      expect.objectContaining({ accountId: savingsId, notRecurring: true }),
      expect.objectContaining({ accountId: checkingId, notRecurring: false }),
    ])
  })

  it("skips duplicates, and possible duplicates unless kept", () => {
    const market = createCategory(db, {
      name: "Market",
      type: "spending",
      hidden: false,
    }).id
    importTransactions(
      db,
      [
        {
          date: "2026-10-05",
          merchant: "Walmart",
          description: "WALMART",
          amount: -42_10,
          categoryId: market,
          accountId: checkingId,
          notes: "",
        },
      ],
      "earlier.csv"
    )
    const preview = previewImport(
      db,
      csv(
        "2026-10-05,Walmart,WALMART,-42.10,Market,Checking,",
        "2026-10-05,Walmart,WAL-MART 0223,-42.10,Market,Checking,",
        "2026-10-07,Employer,PAYROLL,1500,Market,Checking,"
      )
    )
    const rows = resolveRows(preview, choices())
    const skipping = review(rows, [], none)
    expect(skipping.duplicates.map((row) => row.line)).toEqual([2])
    expect(skipping.possible.map((row) => row.line)).toEqual([3])
    expect(skipping.ready.map((row) => row.line)).toEqual([4])
    expect(skipping.flagged.map((row) => row.line)).toEqual([3])

    const keeping = new Set([3])
    expect(
      review(rows, [], { leftOut: new Set(), keepPossible: keeping }).ready
    ).toHaveLength(2)
    expect(
      importedRows(rows, { keepPossible: keeping, unflagged: new Set() })
    ).toHaveLength(2)
  })

  it("stops counting a problem row once it's left out", () => {
    const preview = previewImport(
      db,
      csv("bad,Walmart,WALMART,abc,Groceries,Checking,")
    )
    const rows = resolveRows(preview, choices())
    const [row] = rows
    expect(row && shownDate(row)).toBe(false)
    expect(row && categoryHelps(row)).toBe(false)
    const summary = review(rows, [], { ...none, leftOut: new Set([2]) })
    expect(summary.problems).toEqual([])
    expect(importLabel(summary)).toBe("Nothing new to import")
  })

  it.each([
    [1, 0, "Imported 1 transaction"],
    [3, 2, "Imported 3 transactions; skipped 2 duplicates"],
  ])("reports %i added and %i skipped", (added, skipped, message) => {
    expect(importedMessage(added, skipped)).toBe(message)
  })

  it("turns a line on and off without changing the original set", () => {
    const lines = new Set([2])
    expect([...toggled(lines, 3, true)]).toEqual([2, 3])
    expect([...toggled(lines, 2, false)]).toEqual([])
    expect([...lines]).toEqual([2])
  })

  it("restores a saved draft only when it has the right shape", () => {
    const draft = {
      name: "october.csv",
      text: "date",
      overrides: { "2": 5 },
      accountFor: {},
      unflagged: [],
    }
    expect(parseDraft(JSON.stringify(draft))).toEqual(draft)
    expect(parseDraft(JSON.stringify({ name: "october.csv" }))).toBeUndefined()
    expect(parseDraft("{not json")).toBeUndefined()
    expect(parseDraft(null)).toBeUndefined()
  })
})
