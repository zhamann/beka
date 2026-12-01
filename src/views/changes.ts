import type { DatabaseSync } from "node:sqlite"

import { listActivity } from "@/server/activity"
import { parseId } from "@/server/params"

const day = (at: string | undefined) => {
  if (!at) return undefined
  const date = new Date(at)
  return `${date.getFullYear()}-${String(date.getMonth() + 1).padStart(2, "0")}-${String(date.getDate()).padStart(2, "0")}`
}

const formatTime = (at: string) =>
  new Date(at).toLocaleTimeString("en-US", {
    hour: "numeric",
    minute: "2-digit",
  })

export function changesView(db: DatabaseSync, url: URL) {
  const beforeId = parseId(url.searchParams.get("before"))
  const by = url.searchParams.get("by")
  const actor = by === "agent" || by === "app" ? by : undefined
  const entries = listActivity(db, { beforeId, actor })
  const filters = [
    { label: "Everything", value: undefined },
    { label: "By your agent", value: "agent" },
    { label: "In the app", value: "app" },
  ] as const
  const last = entries.at(-1)
  return { day, formatTime, actor, entries, filters, last }
}
