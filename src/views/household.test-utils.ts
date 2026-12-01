import { mkdtempSync, rmSync } from "node:fs"
import { tmpdir } from "node:os"
import { join } from "node:path"

import { closeDatabase, getDatabase, chooseDataDir } from "@/server/database"
import { loadSeed, readSeed } from "@/server/seed"

export const SAMPLE_DAY = "2026-11-06"

export function sampleHousehold() {
  const dir = mkdtempSync(join(tmpdir(), "beka-views-"))
  chooseDataDir(dir)
  loadSeed(readSeed("sample/seed.json"), { on: SAMPLE_DAY })
  return {
    db: getDatabase(),
    close: () => {
      closeDatabase()
      rmSync(dir, { recursive: true, force: true })
    },
  }
}

export function emptyHousehold() {
  const dir = mkdtempSync(join(tmpdir(), "beka-views-"))
  chooseDataDir(dir)
  return {
    db: getDatabase(),
    close: () => {
      closeDatabase()
      rmSync(dir, { recursive: true, force: true })
    },
  }
}

export const page = (path: string) => new URL(path, "http://localhost")
