import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { logChange } from "./activity"
import { jsonColumn, transaction } from "./database"

const freshnessRulesSchema = z.object({
  balances: z.boolean().default(true),
  balanceDays: z.number().default(30),
  transactions: z.boolean().default(true),
  rotatingCategories: z.boolean().default(true),
  taxTables: z.boolean().default(true),
})

export type FreshnessRules = z.infer<typeof freshnessRulesSchema>

export const DEFAULT_RULES = freshnessRulesSchema.parse({})

const settingRow = z.object({ value: jsonColumn })

export function freshnessRules(db: DatabaseSync): FreshnessRules {
  const row = settingRow
    .optional()
    .parse(
      db.prepare("SELECT value FROM settings WHERE key = 'freshness'").get()
    )
  return row ? freshnessRulesSchema.parse(row.value) : DEFAULT_RULES
}

export function updateFreshnessRules(
  db: DatabaseSync,
  rules: FreshnessRules
): FreshnessRules {
  return transaction(db, () => {
    const before = freshnessRules(db)
    db.prepare(
      "INSERT INTO settings (key, value) VALUES ('freshness', ?) ON CONFLICT (key) DO UPDATE SET value = excluded.value"
    ).run(JSON.stringify(rules))
    logChange(db, {
      action: "update",
      entity: "settings",
      summary: "Updated the out-of-date rules",
      before,
      after: rules,
    })
    return rules
  })
}
