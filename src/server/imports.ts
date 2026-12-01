import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { parseCsv } from "@/lib/csv"
import { ISO_DATE, today } from "@/lib/dates"

import { listAccounts } from "./accounts"
import { ACTORS, currentActor, logChange } from "./activity"
import { listCategories } from "./categories"
import { transaction } from "./database"
import { BekaError, notFound } from "./errors"
import { linkRecurring, listRecurring, matchRecurring } from "./recurring"
import { suggestRecurring } from "./recurring-detection"

export const IMPORT_COLUMNS = [
  "date",
  "merchant",
  "description",
  "amount",
  "category",
  "account",
  "notes",
] as const

const storedCharge = z.object({
  accountId: z.number(),
  date: z.string(),
  amount: z.number(),
  description: z.string(),
})

const merchantCategory = z.object({ merchant: z.string(), name: z.string() })

const REQUIRED_COLUMNS = IMPORT_COLUMNS.filter((c) => c !== "notes")

export const IMPORT_ROW_LIMIT = 20_000

export interface ImportRow {
  date: string
  merchant: string
  description: string
  amount: number
  categoryId: number
  accountId: number
  notes: string
  notRecurring?: boolean
}

export interface PreviewRow {
  line: number
  date: string
  merchant: string
  description: string
  amount: number
  category: string
  account: string
  notes: string
  categoryId: number | null
  accountId: number | null
  errors: string[]
  duplicate: boolean
  possibleDuplicate: boolean
  usualCategory: string | null
  recurring: { id: number; name: string } | null
}

export interface Preview {
  rows: PreviewRow[]
  fileError: string | null
  unknownCategories: string[]
  unknownAccounts: string[]
}

export function parseAmount(text: string): number | null {
  let value = text.trim().replace(/[$,\s]/g, "")
  let negative = false
  if (/^\(.*\)$/.test(value)) {
    negative = true
    value = value.slice(1, -1)
  }
  if (!/^[-+]?\d+(\.\d+)?$/.test(value)) return null
  const cents = Math.round(Number(value) * 100)
  return negative ? -cents : cents
}

export function parseDate(text: string): string | null {
  const value = text.trim()
  const [, month, day, year] =
    /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(value) ?? []
  const iso =
    month && day && year
      ? `${year}-${month.padStart(2, "0")}-${day.padStart(2, "0")}`
      : value
  if (!ISO_DATE.test(iso)) return null
  const y = Number(iso.slice(0, 4))
  const m = Number(iso.slice(5, 7))
  const d = Number(iso.slice(8, 10))
  const date = new Date(y, m - 1, d)
  return date.getFullYear() === y &&
    date.getMonth() === m - 1 &&
    date.getDate() === d
    ? iso
    : null
}

const duplicateKey = (row: {
  accountId: number
  date: string
  amount: number
  description: string
}) =>
  `${row.accountId}|${row.date}|${row.amount}|${row.description.trim().toLowerCase()}`

function existingCounts(
  db: DatabaseSync,
  rows: { accountId: number; date: string }[]
) {
  const counts = new Map<string, number>()
  const dates = rows.map((r) => r.date).toSorted()
  const [first] = dates
  const last = dates.at(-1)
  if (!first || !last) return counts
  const stored = storedCharge.array().parse(
    db
      .prepare(
        `SELECT account_id AS accountId, date, amount, description FROM transactions
       WHERE date BETWEEN ? AND ?`
      )
      .all(first, last)
  )
  for (const row of stored) {
    const key = duplicateKey(row)
    counts.set(key, (counts.get(key) ?? 0) + 1)
  }
  return counts
}

interface DuplicateCandidate {
  accountId: number | null
  date: string
  amount: number
  description: string
}

function markDuplicates(
  db: DatabaseSync,
  rows: DuplicateCandidate[]
): boolean[] {
  const valid = rows.flatMap(({ accountId, date, amount, description }) =>
    accountId === null ? [] : [{ accountId, date, amount, description }]
  )
  const remaining = existingCounts(db, valid)
  return rows.map((row) => {
    if (row.accountId === null) return false
    const key = duplicateKey({
      accountId: row.accountId,
      date: row.date,
      amount: row.amount,
      description: row.description,
    })
    const left = remaining.get(key) ?? 0
    if (left === 0) return false
    remaining.set(key, left - 1)
    return true
  })
}

function usualCategories(db: DatabaseSync): Map<string, string> {
  const rows = merchantCategory.array().parse(
    db
      .prepare(
        `SELECT merchant, name, count(*) AS count, max(date) AS last FROM (
         SELECT t.merchant, c.name, t.date,
           row_number() OVER (PARTITION BY lower(t.merchant) ORDER BY t.date DESC, t.id DESC) AS n
         FROM transactions t JOIN categories c ON c.id = t.category_id
       ) WHERE n <= 10
       GROUP BY lower(merchant), name ORDER BY lower(merchant), count DESC, last DESC`
      )
      .all()
  )
  const usual = new Map<string, string>()
  for (const row of rows) {
    const key = row.merchant.toLowerCase()
    if (!usual.has(key)) usual.set(key, row.name)
  }
  return usual
}

export function previewImport(db: DatabaseSync, csv: string): Preview {
  const [header, ...lines] = parseCsv(csv)
  const empty = { rows: [], unknownCategories: [], unknownAccounts: [] }
  if (!header) return { ...empty, fileError: "The file is empty." }
  const columns = header.map((name) => name.trim().toLowerCase())
  const missing = REQUIRED_COLUMNS.filter((name) => !columns.includes(name))
  if (missing.length) {
    return {
      ...empty,
      fileError: `The file needs ${missing.length === 1 ? "a column" : "columns"} named ${missing.join(", ")}. Its first row should name these columns, in order: ${IMPORT_COLUMNS.join(", ")}`,
    }
  }
  if (lines.length > IMPORT_ROW_LIMIT) {
    return {
      ...empty,
      fileError: `Upload at most ${IMPORT_ROW_LIMIT.toLocaleString()} rows at a time.`,
    }
  }
  const column = (row: string[], name: string) =>
    (row[columns.indexOf(name)] ?? "").trim()

  const categories = new Map(
    listCategories(db).map((c) => [c.name.toLowerCase(), c])
  )
  const accounts = new Map(
    [...listAccounts(db), ...listAccounts(db, { archived: true })].map((a) => [
      a.name.toLowerCase(),
      a,
    ])
  )
  const usual = usualCategories(db)
  const payments = listRecurring(db)
  const unknownCategories = new Set<string>()
  const unknownAccounts = new Set<string>()

  const rows: PreviewRow[] = lines.map((line, index) => {
    const errors: string[] = []
    const rawDate = column(line, "date")
    const date = parseDate(rawDate)
    if (!date) errors.push(`“${rawDate}” isn't a date like 2026-11-06.`)
    const rawAmount = column(line, "amount")
    const amount = parseAmount(rawAmount)
    if (amount === null)
      errors.push(`“${rawAmount}” isn't an amount like -12.34.`)
    const merchant = column(line, "merchant")
    if (!merchant) errors.push("The merchant is blank.")
    const categoryName = column(line, "category")
    const category = categories.get(categoryName.toLowerCase())
    if (!category) {
      errors.push(
        categoryName
          ? `There's no category named “${categoryName}”.`
          : "The category is blank."
      )
      if (categoryName) unknownCategories.add(categoryName)
    }
    const accountName = column(line, "account")
    const account = accounts.get(accountName.toLowerCase())
    if (!account) {
      errors.push(
        accountName
          ? `There's no account named “${accountName}”.`
          : "The account is blank."
      )
      if (accountName) unknownAccounts.add(accountName)
    }
    const usualName = usual.get(merchant.toLowerCase())
    return {
      line: index + 2,
      date: date ?? rawDate,
      merchant,
      description: column(line, "description"),
      amount: amount ?? 0,
      category: category?.name ?? categoryName,
      account: account?.name ?? accountName,
      notes: column(line, "notes"),
      categoryId: category?.id ?? null,
      accountId: account?.id ?? null,
      errors,
      duplicate: false,
      possibleDuplicate: false,
      usualCategory:
        usualName && category && usualName !== category.name ? usualName : null,
      recurring:
        amount !== null && amount < 0 && category?.type === "spending"
          ? matchRecurring(payments, merchant, -amount)
          : null,
    }
  })
  const duplicates = markDuplicates(
    db,
    rows.map((row) => ({
      ...row,
      accountId: row.errors.length ? null : row.accountId,
    }))
  )
  for (const [index, row] of rows.entries())
    row.duplicate = duplicates[index] ?? false
  const sameCharge = db.prepare(
    `SELECT 1 FROM transactions WHERE account_id = ? AND date = ? AND amount = ?
     AND lower(merchant) = lower(?) LIMIT 1`
  )
  for (const row of rows) {
    if (row.duplicate || row.errors.length || row.accountId === null) continue
    row.possibleDuplicate =
      sameCharge.get(row.accountId, row.date, row.amount, row.merchant) !==
      undefined
  }
  return {
    rows,
    fileError: null,
    unknownCategories: [...unknownCategories].toSorted(),
    unknownAccounts: [...unknownAccounts].toSorted(),
  }
}

export interface ImportResult {
  importId: number | null
  added: number
  skipped: number
}

export function importTransactions(
  db: DatabaseSync,
  rows: ImportRow[],
  fileName = "",
  on = today()
): ImportResult {
  return transaction(db, () => {
    const categoryIds = new Set(listCategories(db).map((c) => c.id))
    const accountIds = new Set(
      [...listAccounts(db), ...listAccounts(db, { archived: true })].map(
        (a) => a.id
      )
    )
    rows.forEach((row, index) => {
      if (!categoryIds.has(row.categoryId) || !accountIds.has(row.accountId)) {
        throw new BekaError(
          "not-found",
          `Row ${index + 1} names an account or category that no longer exists.`
        )
      }
      if (!parseDate(row.date))
        throw new BekaError("invalid", `Row ${index + 1} has an invalid date.`)
      if (!row.merchant.trim())
        throw new BekaError("invalid", `Row ${index + 1} has no merchant.`)
    })
    const duplicates = markDuplicates(db, rows)
    const fresh = rows.filter((_, index) => !duplicates[index])
    if (fresh.length === 0)
      return { importId: null, added: 0, skipped: rows.length }

    const importId = Number(
      db
        .prepare(
          "INSERT INTO imports (imported_at, actor, file_name, added, skipped) VALUES (?, ?, ?, ?, ?)"
        )
        .run(
          new Date().toISOString(),
          currentActor(),
          fileName.trim(),
          fresh.length,
          rows.length - fresh.length
        ).lastInsertRowid
    )
    const insert = db.prepare(
      `INSERT INTO transactions (date, account_id, merchant, description, amount, category_id, notes, import_id, not_recurring)
       VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)`
    )
    for (const row of fresh) {
      insert.run(
        row.date,
        row.accountId,
        row.merchant.trim(),
        row.description.trim(),
        row.amount,
        row.categoryId,
        row.notes.trim(),
        importId,
        row.notRecurring ? 1 : 0
      )
    }
    linkRecurring(db)
    suggestRecurring(db, on)
    logChange(db, {
      action: "import",
      entity: "import",
      entityId: importId,
      summary: `Imported ${fresh.length} transactions${fileName ? ` from ${fileName}` : ""}`,
      after: {
        added: fresh.length,
        skipped: rows.length - fresh.length,
        fileName,
      },
    })
    return {
      importId,
      added: fresh.length,
      skipped: rows.length - fresh.length,
    }
  })
}

const importRow = z.object({
  id: z.number(),
  importedAt: z.string(),
  actor: z.enum(ACTORS),
  fileName: z.string(),
  added: z.number(),
  skipped: z.number(),
  remaining: z.number(),
  firstDate: z.string().nullable(),
  lastDate: z.string().nullable(),
})

export type ImportRecord = z.infer<typeof importRow>

export function listImports(db: DatabaseSync): ImportRecord[] {
  return importRow.array().parse(
    db
      .prepare(
        `SELECT i.id, i.imported_at AS importedAt, i.actor, i.file_name AS fileName, i.added, i.skipped,
       count(t.id) AS remaining, min(t.date) AS firstDate, max(t.date) AS lastDate
       FROM imports i LEFT JOIN transactions t ON t.import_id = i.id
       GROUP BY i.id ORDER BY i.id DESC`
      )
      .all()
  )
}

export function undoImport(db: DatabaseSync, id: number): number {
  return transaction(db, () => {
    const record = listImports(db).find((i) => i.id === id)
    if (!record) throw notFound("import")
    db.prepare("DELETE FROM imports WHERE id = ?").run(id)
    logChange(db, {
      action: "undo",
      entity: "import",
      entityId: id,
      summary: `Undid an import, deleting ${record.remaining} transactions`,
      before: record,
    })
    return record.remaining
  })
}
