import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { page, sampleHousehold } from "./household.test-utils"
import { changesView } from "./changes"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("the change log", () => {
  it("lists changes newest first and offers filters by who made them", () => {
    const { entries, filters, actor } = changesView(
      household.db,
      page("/settings/changes")
    )
    expect(entries.length).toBeGreaterThan(0)
    expect(entries[0]!.id).toBeGreaterThan(entries.at(-1)!.id)
    expect(filters.map((filter) => filter.label)).toEqual([
      "Everything",
      "By your agent",
      "In the app",
    ])
    expect(actor).toBeUndefined()
  })

  it("shows only the agent's changes when asked", () => {
    const { entries, actor } = changesView(
      household.db,
      page("/settings/changes?by=agent")
    )
    expect(actor).toBe("agent")
    expect(entries).toEqual([])
  })
})
