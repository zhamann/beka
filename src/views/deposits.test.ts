import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { page, SAMPLE_DAY, sampleHousehold } from "./household.test-utils"
import { depositsView } from "./deposits"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("the deposit calendar", () => {
  it("settles past months where every deposit arrived", () => {
    const { months, year } = depositsView(
      household.db,
      page("/income/deposits"),
      SAMPLE_DAY
    )
    expect(year).toBe(2026)
    expect(months).toHaveLength(12)
    const october = months.find((month) => month.id === "month-2026-10")!
    expect(october).toMatchObject({ settled: true, current: false })
    expect(october.found).toBe(october.checked)
  })

  it("leaves this month open while deposits are still to come", () => {
    const { months } = depositsView(
      household.db,
      page("/income/deposits"),
      SAMPLE_DAY
    )
    const november = months.find((month) => month.id === "month-2026-11")!
    expect(november).toMatchObject({ settled: false, current: true })
    expect(november.expected).toBeGreaterThan(0)
  })

  it("shows another year when asked", () => {
    const view = depositsView(
      household.db,
      page("/income/deposits?year=2025"),
      SAMPLE_DAY
    )
    expect(view.year).toBe(2025)
    expect(view.yearLink(2026)).toBe("/income/deposits")
  })
})
