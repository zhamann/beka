import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { page, SAMPLE_DAY, sampleHousehold } from "./household.test-utils"
import { spendingView } from "./spending"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("the spending page", () => {
  it("shows the last 12 complete months and the month so far, the last complete one first on phones", () => {
    const view = spendingView(household.db, page("/spending"), SAMPLE_DAY)
    expect(view.columns).toHaveLength(13)
    expect(view.columns.at(-1)).toBe("2026-11")
    expect(view.mobileMonth).toBe("2026-10")
    expect(view.ranges.map((range) => [range.label, range.current])).toEqual([
      ["Last 12 months", true],
      ["2026", false],
      ["2025", false],
    ])
  })

  it("shows a whole year when asked", () => {
    const view = spendingView(
      household.db,
      page("/spending?year=2026"),
      SAMPLE_DAY
    )
    expect(view.columns[0]).toBe("2026-01")
    expect(view.ranges.find((range) => range.current)?.label).toBe("2026")
  })

  it("links each figure to the transactions behind it", () => {
    const view = spendingView(household.db, page("/spending"), SAMPLE_DAY)
    expect(view.cellLink(3, "2026-10")).toBe(
      "/transactions?category=3&month=2026-10&recurring=exclude"
    )
    expect(view.headerMonth("2026-01", 0)).toBe("Jan '26")
  })
})
