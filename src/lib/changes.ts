import { formatDate } from "@/lib/dates"
import { formatMoney } from "@/lib/money"

export interface FieldChange {
  label: string
  before?: string
  after?: string
}

const MONEY =
  /amount|balance|payment|fee|limit|cap|escrow|annual|monthly|value|rate_cents/i

const HIDDEN = new Set(["id", "createdAt", "recordedAt", "importId"])

function label(key: string): string {
  const words = key.replace(/([a-z])([A-Z])/g, "$1 $2").toLowerCase()
  return words.charAt(0).toUpperCase() + words.slice(1)
}

function show(key: string, value: unknown): string {
  if (value === null || value === undefined || value === "") return "—"
  if (typeof value === "boolean") return value ? "Yes" : "No"
  if (typeof value === "number" && MONEY.test(key)) return formatMoney(value)
  if (typeof value === "string" && /^\d{4}-\d{2}-\d{2}$/.test(value))
    return formatDate(value)
  if (
    typeof value === "string" ||
    typeof value === "number" ||
    typeof value === "bigint"
  )
    return String(value)
  return JSON.stringify(value) ?? "—"
}

const isRecord = (value: unknown): value is Record<string, unknown> =>
  typeof value === "object" && value !== null && !Array.isArray(value)

export function describeChange(before: unknown, after: unknown): FieldChange[] {
  const b = isRecord(before) ? before : undefined
  const a = isRecord(after) ? after : undefined
  if (!b && !a) return []
  const keys = [...new Set([...Object.keys(b ?? {}), ...Object.keys(a ?? {})])]
  return keys
    .filter((key) => !HIDDEN.has(key))
    .filter((key) => !key.endsWith("Id"))
    .filter((key) => !(b && a) || show(key, b[key]) !== show(key, a[key]))
    .map((key) => ({
      label: label(key),
      before: b ? show(key, b[key]) : undefined,
      after: a ? show(key, a[key]) : undefined,
    }))
}
