import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { page, SAMPLE_DAY, sampleHousehold } from "./household.test-utils"
import { loansView } from "./loans"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("the loans page", () => {
  it("ranks debts by rate unless asked for the smallest balance first", () => {
    const byRate = loansView(household.db, page("/loans"), SAMPLE_DAY)
    expect(byRate.order).toBe("rate")
    expect(byRate.debts.map((debt) => debt.name)).toEqual([
      "Sam's student loan",
      "Mortgage",
      "Car loan",
    ])
    const byBalance = loansView(
      household.db,
      page("/loans?order=balance"),
      SAMPLE_DAY
    )
    expect(byBalance.debts.map((debt) => debt.name)).toEqual([
      "Car loan",
      "Sam's student loan",
      "Mortgage",
    ])
  })

  it("falls back to rate for an order it doesn't know", () => {
    expect(
      loansView(household.db, page("/loans?order=nope"), SAMPLE_DAY).order
    ).toBe("rate")
  })
})
