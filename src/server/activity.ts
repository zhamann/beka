import { AsyncLocalStorage } from "node:async_hooks"
import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { jsonColumn } from "./database"

export const ACTORS = ["app", "agent"] as const

export type Actor = (typeof ACTORS)[number]

const actorStore = new AsyncLocalStorage<Actor>()

export function runAs<T>(actor: Actor, work: () => T): T {
  return actorStore.run(actor, work)
}

export function currentActor(): Actor {
  return actorStore.getStore() ?? "app"
}

export interface Change {
  action: "create" | "update" | "delete" | "import" | "undo" | "restore"
  entity: string
  entityId?: number
  summary: string
  before?: unknown
  after?: unknown
}

// WARNING: call this inside the change's own transaction.
export function logChange(db: DatabaseSync, change: Change) {
  db.prepare(
    `INSERT INTO activity (at, actor, action, entity, entity_id, summary, before, after)
     VALUES (?, ?, ?, ?, ?, ?, ?, ?)`
  ).run(
    new Date().toISOString(),
    currentActor(),
    change.action,
    change.entity,
    change.entityId ?? null,
    change.summary,
    change.before === undefined ? null : JSON.stringify(change.before),
    change.after === undefined ? null : JSON.stringify(change.after)
  )
}

const activityRow = z.object({
  id: z.number(),
  at: z.string(),
  actor: z.enum(ACTORS),
  action: z.string(),
  entity: z.string(),
  entityId: z.number().nullable(),
  summary: z.string(),
  before: jsonColumn.nullable(),
  after: jsonColumn.nullable(),
})

export type ActivityEntry = z.infer<typeof activityRow>

export const ACTIVITY_PAGE_SIZE = 50

export function listActivity(
  db: DatabaseSync,
  { beforeId, actor }: { beforeId?: number; actor?: Actor } = {}
): ActivityEntry[] {
  return activityRow.array().parse(
    db
      .prepare(
        `SELECT id, at, actor, action, entity, entity_id AS entityId, summary, before, after
       FROM activity WHERE id < ? AND (? IS NULL OR actor = ?)
       ORDER BY id DESC LIMIT ?`
      )
      .all(
        beforeId ?? Number.MAX_SAFE_INTEGER,
        actor ?? null,
        actor ?? null,
        ACTIVITY_PAGE_SIZE
      )
  )
}
