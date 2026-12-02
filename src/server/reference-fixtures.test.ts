import { mkdtempSync, readFileSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"
import { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"
import { describe, expect, it } from "vitest"

import { withReferences } from "@/lib/import-rows"
import { SAMPLE_DAY } from "@/views/household.test-utils"

import {
  chooseDataDir,
  closeDatabase,
  getDatabase,
  userVersion,
} from "./database"
import { importTransactions, previewImport } from "./imports"
import { listRecurring } from "./recurring"
import { findCandidates } from "./recurring-detection"
import { loadSeed, readSeed, type Seed } from "./seed"
import { firstTransactionMonth, spendingTable } from "./spending"

const ON = SAMPLE_DAY
const MONTHS_LATER = "2027-01-31"
const FIXTURES = "../../fixtures"
const FIXED_TIMESTAMP = "2026-11-06T12:00:00.000Z"
const TIMESTAMP = /\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z/g

const sample = readSeed("sample/seed.json")

function household<T>(seed: Seed, read: (db: DatabaseSync) => T): T {
  const dir = mkdtempSync(join(tmpdir(), "beka-fixtures-"))
  try {
    chooseDataDir(dir)
    loadSeed(seed, { on: ON })
    return read(getDatabase())
  } finally {
    closeDatabase()
    rmSync(dir, { recursive: true, force: true })
  }
}

const json = (value: unknown) => `${JSON.stringify(value, null, 2)}\n`

const fixture = (name: string) => `${FIXTURES}/${name}`

const categoryType = z.object({ name: z.string(), type: z.string() })

const linkedTransaction = z.object({
  date: z.string(),
  account: z.string(),
  merchant: z.string(),
  description: z.string(),
  amount_cents: z.number(),
})

const storedPayment = z.object({
  id: z.number(),
  name: z.string(),
  merchant: z.string(),
  frequency: z.string(),
  match_mode: z.string(),
  reference_amount_cents: z.number().nullable(),
  amount_mode: z.string(),
  manual_amount_cents: z.number().nullable(),
  anchor_date: z.string().nullable(),
  card: z.string().nullable(),
  status: z.string(),
})

const schemaObject = z.object({
  type: z.string(),
  name: z.string(),
  sql: z.string(),
})

const quotedRow = z.object({ row: z.string() })
const columnName = z.object({ name: z.string() })
const rowCount = z.object({ count: z.number() })

function forgetSuggestions(db: DatabaseSync) {
  db.exec("DELETE FROM recurring WHERE status = 'suggested'")
}

function spendingFixture(db: DatabaseSync) {
  const from = firstTransactionMonth(db) ?? ON.slice(0, 7)
  const to = ON.slice(0, 7)
  const table = (includeRecurring: boolean) => {
    const result = spendingTable(db, { from, to, includeRecurring, on: ON })
    const shown = result.current
      ? [...result.months, result.current]
      : result.months
    return {
      categories: result.categories.map((category) => ({
        name: category.name,
        by_month_cents: Object.fromEntries(
          shown.map((month) => [month, category.byMonth[month] ?? 0])
        ),
        average_cents: category.average,
      })),
      totals_cents: result.totals,
      average_cents: result.average,
    }
  }
  const { months, current } = spendingTable(db, { from, to, on: ON })
  return {
    on: ON,
    complete_months: months,
    current_month: current,
    category_types: Object.fromEntries(
      categoryType
        .array()
        .parse(
          db.prepare("SELECT name, type FROM categories ORDER BY id").all()
        )
        .map(({ name, type }) => [name, type])
    ),
    excluding_recurring: table(false),
    including_recurring: table(true),
  }
}

function candidatesFixture(db: DatabaseSync) {
  forgetSuggestions(db)
  return findCandidates(db, ON)
    .map((candidate) => ({
      merchant: candidate.merchant,
      frequency: candidate.frequency,
      match_mode: candidate.matchMode,
      reference_amount_cents: candidate.referenceAmount,
      last_date: candidate.lastDate,
      count: candidate.count,
    }))
    .toSorted(
      (a, b) =>
        a.merchant.localeCompare(b.merchant) ||
        a.reference_amount_cents - b.reference_amount_cents
    )
}

function linksFixture(db: DatabaseSync) {
  const payments = storedPayment.array().parse(
    db
      .prepare(
        `SELECT r.id, r.name, r.merchant, r.frequency, r.match_mode, r.reference_amount AS reference_amount_cents,
         r.amount_mode, r.manual_amount AS manual_amount_cents, r.anchor_date, a.name AS card, r.status
         FROM recurring r LEFT JOIN accounts a ON a.id = r.card_id
         WHERE r.status != 'suggested' ORDER BY r.name COLLATE NOCASE, r.id`
      )
      .all()
  )
  const linked = db.prepare(
    `SELECT t.date, a.name AS account, t.merchant, t.description, t.amount AS amount_cents
     FROM transactions t JOIN accounts a ON a.id = t.account_id
     WHERE t.recurring_id = ? ORDER BY t.date, t.id`
  )
  return payments.map(({ id, ...payment }) =>
    Object.assign(payment, {
      transactions: linkedTransaction.array().parse(linked.all(id)),
    })
  )
}

function statusFixture(db: DatabaseSync) {
  return [ON, MONTHS_LATER].map((on) => ({
    on,
    payments: listRecurring(db, { statuses: ["active", "ended"], on }).map(
      (payment) => ({
        name: payment.name,
        merchant: payment.merchant,
        status: payment.status,
        frequency: payment.frequency,
        last_charge: payment.lastCharge,
        next_charge: payment.nextCharge,
        overdue: payment.overdue,
        amount_cents: payment.amount,
        monthly_cents: payment.monthly,
      })
    ),
  }))
}

function importFixture(db: DatabaseSync, csv: string) {
  const preview = previewImport(db, csv)
  const result = importTransactions(
    db,
    preview.rows.flatMap(withReferences),
    "import-duplicates.csv",
    ON
  )
  return {
    errors: preview.rows.flatMap((row) => row.errors),
    rows: preview.rows.map((row) => ({
      line: row.line,
      date: row.date,
      account: row.account,
      merchant: row.merchant,
      description: row.description,
      amount_cents: row.amount,
      category: row.category,
      decision: row.duplicate ? "skip" : "import",
    })),
    added: result.added,
    skipped: result.skipped,
  }
}

function schemaObjects(db: DatabaseSync) {
  return schemaObject
    .array()
    .parse(
      db
        .prepare(
          "SELECT type, name, sql FROM sqlite_schema WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY rowid"
        )
        .all()
    )
}

function tableRows(db: DatabaseSync, table: string): string[] {
  const values = columnName
    .array()
    .parse(db.prepare("SELECT name FROM pragma_table_info(?)").all(table))
    .map(({ name }) => `quote("${name}")`)
    .join(" || ', ' || ")
  return quotedRow
    .array()
    .parse(
      db.prepare(`SELECT ${values} AS row FROM "${table}" ORDER BY rowid`).all()
    )
    .map(({ row }) => `INSERT INTO "${table}" VALUES (${row});`)
}

function dump(db: DatabaseSync): string {
  const { user_version: version } = userVersion.parse(
    db.prepare("PRAGMA user_version").get()
  )
  const objects = schemaObjects(db)
  const tables = objects.filter((o) => o.type === "table")
  const lines = [
    `-- The made-up household from sample/ in the web app's schema, user_version ${version}. Regenerate with bun run fixtures.`,
    `PRAGMA user_version = ${version};`,
    "PRAGMA foreign_keys = OFF;",
    "BEGIN;",
  ]
  for (const table of tables)
    lines.push(`${table.sql};`, ...tableRows(db, table.name))
  for (const other of objects.filter((o) => o.type !== "table"))
    lines.push(`${other.sql};`)
  lines.push("COMMIT;")
  return `${lines.join("\n").replaceAll(TIMESTAMP, FIXED_TIMESTAMP)}\n`
}

function rowCounts(db: DatabaseSync) {
  return schemaObjects(db)
    .filter((o) => o.type === "table")
    .map(({ name }) => [
      name,
      rowCount.parse(
        db.prepare(`SELECT count(*) AS count FROM "${name}"`).get()
      ).count,
    ])
}

describe("reference fixtures for the Rust port", () => {
  it("records spending by month and category", async () => {
    const spending = household(sample, spendingFixture)

    expect(spending.category_types.Uncategorized).toBe("spending")
    await expect(json(spending)).toMatchFileSnapshot(fixture("spending.json"))
  })

  it("records recurring candidates before and after any are confirmed", async () => {
    const detection = {
      on: ON,
      before_any_recurring: household(
        { ...sample, recurring: undefined },
        candidatesFixture
      ),
      sample_household: household(sample, candidatesFixture),
    }

    expect(detection.before_any_recurring.length).toBeGreaterThan(
      detection.sample_household.length
    )
    await expect(json(detection)).toMatchFileSnapshot(
      fixture("recurring-detection.json")
    )
  })

  it("records which transactions each recurring payment links", async () => {
    const links = household(sample, linksFixture)

    expect(links.some((payment) => payment.transactions.length > 0)).toBe(true)
    await expect(json(links)).toMatchFileSnapshot(
      fixture("recurring-links.json")
    )
  })

  it("records last, next and overdue for recurring payments", async () => {
    const status = household(sample, statusFixture)

    expect(
      status.map(({ payments }) => payments.some((p) => p.overdue))
    ).toEqual([false, true])
    await expect(json(status)).toMatchFileSnapshot(
      fixture("recurring-status.json")
    )
  })

  it("records which rows an import skips as duplicates", async () => {
    const csv = readFileSync("fixtures/import-duplicates.csv", "utf8")
    const { errors, ...imported } = household(sample, (db) =>
      importFixture(db, csv)
    )

    expect(errors).toEqual([])
    expect(imported.added).toBe(
      imported.rows.filter((row) => row.decision === "import").length
    )
    await expect(json(imported)).toMatchFileSnapshot(
      fixture("import-duplicates.json")
    )
  })

  it("dumps the household in the old schema as SQL that loads back", async () => {
    const { sql, counts } = household(sample, (db) => ({
      sql: dump(db),
      counts: rowCounts(db),
    }))
    const restored = new DatabaseSync(":memory:")
    restored.exec(sql)
    const version = userVersion.parse(
      restored.prepare("PRAGMA user_version").get()
    )
    const restoredCounts = rowCounts(restored)
    restored.close()

    expect(version).toEqual({ user_version: 9 })
    expect(restoredCounts).toEqual(counts)
    await expect(sql).toMatchFileSnapshot(fixture("v0-sample.sql"))
  })
})
