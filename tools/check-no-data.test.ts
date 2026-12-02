import { spawnSync } from "node:child_process"
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs"
import { tmpdir } from "node:os"
import { dirname, join, resolve } from "node:path"

import { afterEach, beforeEach, describe, expect, it } from "vitest"

const script = resolve("tools/check-no-data")
const SQLITE_HEADER = "SQLite format 3\0"

let repo: string

const isolated = { PATH: "/usr/bin:/bin", GIT_CONFIG_NOSYSTEM: "1" }

function run(command: string, args: string[]) {
  return spawnSync(command, args, {
    cwd: repo,
    encoding: "utf8",
    env: { ...isolated, HOME: repo },
  })
}

function git(args: string[]) {
  const result = run("git", args)
  if (result.status !== 0) throw new Error(result.stderr)
}

function stage(path: string, content: string | Buffer) {
  mkdirSync(dirname(join(repo, path)), { recursive: true })
  writeFileSync(join(repo, path), content)
  git(["add", "--force", path])
}

beforeEach(() => {
  repo = mkdtempSync(join(tmpdir(), "check-no-data-"))
  git(["init", "--quiet"])
  stage("README.md", "# A household\n")
})

afterEach(() => {
  rmSync(repo, { recursive: true, force: true })
})

describe("check-no-data", () => {
  it("passes a repository of ordinary files", () => {
    stage("docs/notes.md", "It reads the SQLite format 3 header.\n")
    stage("src/pages/backups/restore.ts", "export {}\n")

    const result = run(script, [])

    expect(result.status).toBe(0)
    expect(result.stderr).toBe("")
  })

  it.each([
    ["beka.db", "is named like a SQLite database"],
    ["nested/beka.db-wal", "is named like a SQLite database"],
    ["beka.db-shm", "is named like a SQLite database"],
    ["export.sqlite", "is named like a SQLite database"],
    ["export.sqlite3", "is named like a SQLite database"],
    ["beka.db.gz", "is named like a SQLite database"],
    ["data/seed.json", "sits under data/ or local/"],
    ["local/transactions.csv", "sits under data/ or local/"],
    ["sample/local/seed.json", "sits under data/ or local/"],
    ["backups/latest", "is a backup"],
    ["seed.json.bak", "is a backup"],
    ["beka-2026-11-06-manual-123456789", "is a backup"],
  ])("rejects %s, which %s", (path, reason) => {
    stage(path, "{}\n")

    const result = run(script, [])

    expect(result.status).toBe(1)
    expect(result.stderr).toContain(`${path} ${reason}`)
  })

  it("rejects a SQLite database whatever it's named", () => {
    stage("fixtures/notes.txt", Buffer.from(`${SQLITE_HEADER}\x10\x00\x01\x01`))

    const result = run(script, [])

    expect(result.status).toBe(1)
    expect(result.stderr).toContain("fixtures/notes.txt is a SQLite database")
  })

  it("checks what's staged rather than the working copy", () => {
    stage("fixtures/notes.txt", Buffer.from(SQLITE_HEADER))
    writeFileSync(join(repo, "fixtures/notes.txt"), "plain text\n")

    expect(run(script, []).status).toBe(1)
  })
})
