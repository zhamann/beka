import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { sampleHousehold } from "./household.test-utils"
import { accountsView } from "./accounts"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("the accounts page", () => {
  it("adds assets and debts up to net worth", () => {
    const { worth, accounts } = accountsView(household.db)
    expect(accounts).toHaveLength(13)
    expect(worth.assets - worth.debts).toBe(worth.net)
  })

  it("points each kind of debt to its own page", () => {
    const { debtLines, worth } = accountsView(household.db)
    expect(
      debtLines.map((line) => [line.label, line.href, line.count])
    ).toEqual([
      ["Loans", "/loans", 3],
      ["Credit cards", "/cards", 3],
    ])
    expect(debtLines.reduce((sum, line) => sum + line.amount, 0)).toBe(
      worth.debts
    )
  })
})
