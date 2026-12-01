import { mkdirSync } from "node:fs"
import { dirname, join } from "node:path"
import { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { readConfig } from "./config"

// WARNING: never edit a migration after it ships; add a new file instead.
const migrations = Object.entries(
  import.meta.glob<string>("./migrations/*.sql", {
    query: "?raw",
    import: "default",
    eager: true,
  })
)
  .toSorted(([a], [b]) => a.localeCompare(b))
  .map(([, sql]) => sql)

export function openDatabase(path: string): DatabaseSync {
  if (path !== ":memory:") mkdirSync(dirname(path), { recursive: true })

  const db = new DatabaseSync(path)
  db.exec("PRAGMA journal_mode = WAL")
  db.exec("PRAGMA foreign_keys = ON")
  migrate(db)
  return db
}

export const jsonColumn = z
  .string()
  .transform((text): unknown => JSON.parse(text))

export const sqliteBoolean = z.number().transform((flag) => flag === 1)

export const userVersion = z.object({ user_version: z.number() })

function migrate(db: DatabaseSync) {
  const { user_version: applied } = userVersion.parse(
    db.prepare("PRAGMA user_version").get()
  )

  for (const [index, sql] of migrations.entries()) {
    if (index < applied) continue
    transaction(db, () => {
      db.exec(sql)
      db.exec(`PRAGMA user_version = ${index + 1}`)
    })
  }
}

let savepoints = 0

export function transaction<T>(db: DatabaseSync, run: () => T): T {
  const nested = db.isTransaction
  const savepoint = `nested_${++savepoints}`
  db.exec(nested ? `SAVEPOINT ${savepoint}` : "BEGIN")
  try {
    const result = run()
    db.exec(nested ? `RELEASE ${savepoint}` : "COMMIT")
    return result
  } catch (error) {
    db.exec(
      nested ? `ROLLBACK TO ${savepoint}; RELEASE ${savepoint}` : "ROLLBACK"
    )
    throw error
  }
}

let shared: DatabaseSync | undefined
let chosenDataDir: string | undefined

export function dataDir(): string {
  return chosenDataDir ?? readConfig().dataDir
}

export function chooseDataDir(dir: string) {
  closeDatabase()
  chosenDataDir = dir
}

export function databasePath(): string {
  return join(dataDir(), "beka.db")
}

export function getDatabase(): DatabaseSync {
  if (shared) return shared
  const opened = openDatabase(databasePath())
  shared = opened
  onOpen.forEach((listener) => listener(opened))
  return opened
}

const onOpen: ((db: DatabaseSync) => void)[] = []

export function whenDatabaseOpens(listener: (db: DatabaseSync) => void) {
  onOpen.push(listener)
  if (shared) listener(shared)
}

export function closeDatabase() {
  shared?.close()
  shared = undefined
}

export const SCHEMA_VERSION = migrations.length
