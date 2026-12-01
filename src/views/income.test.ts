import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { page, SAMPLE_DAY, sampleHousehold } from "./household.test-utils"
import { incomeView } from "./income"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("the income page", () => {
  it("has a column per person and one for the household", () => {
    const { columns } = incomeView(household.db, page("/income"), SAMPLE_DAY)
    expect(columns.map((column) => column.label)).toEqual([
      "Alex",
      "Sam",
      "Household",
    ])
    const [alex, sam, both] = columns
    expect(both!.totals.gross).toBe(alex!.totals.gross + sam!.totals.gross)
  })

  it("counts deposits and other income as money coming in", () => {
    const { incoming } = incomeView(household.db, page("/income"), SAMPLE_DAY)
    expect(incoming("deposited")).toBe(true)
    expect(incoming("otherIncome")).toBe(true)
    expect(incoming("federal")).toBe(false)
  })
})
