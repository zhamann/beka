import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { page, sampleHousehold } from "./household.test-utils"
import { transactionsView } from "./transactions"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("the transactions page", () => {
  it("pages through every transaction, 50 at a time", () => {
    const view = transactionsView(household.db, page("/transactions"))
    expect(view.filtered).toBe(false)
    expect(view.total).toBe(534)
    expect(view.pages).toBe(11)
    expect([view.firstShown, view.lastShown]).toEqual([1, 50])
    expect(view.pageLink(2)).toBe("/transactions?page=2")
  })

  it("narrows to a month", () => {
    const view = transactionsView(
      household.db,
      page("/transactions?month=2026-10")
    )
    expect(view.filtered).toBe(true)
    expect(view.month).toBe("2026-10")
    expect(view.transactions.every((t) => t.date.startsWith("2026-10"))).toBe(
      true
    )
  })
})
