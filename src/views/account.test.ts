import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { SAMPLE_DAY, sampleHousehold } from "./household.test-utils"
import { accountView } from "./account"
import { listAccounts } from "@/server/accounts"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("an account's page", () => {
  it("is missing for an id that isn't an account", () => {
    expect(accountView(household.db, "9999", SAMPLE_DAY)).toBeUndefined()
    expect(accountView(household.db, "abc", SAMPLE_DAY)).toBeUndefined()
  })

  it("links a loan back to Loans, with its terms", () => {
    const mortgage = listAccounts(household.db).find(
      (account) => account.name === "Mortgage"
    )!
    const view = accountView(household.db, String(mortgage.id), SAMPLE_DAY)!
    expect(view.parent).toEqual({ label: "Loans", href: "/loans" })
    expect(view.loan?.loanType).toBeDefined()
    expect(view.card).toBeUndefined()
  })

  it("signs a change in balance", () => {
    const view = accountView(household.db, "1", SAMPLE_DAY)!
    expect(view.signed(1250)).toBe("+$12.50")
    expect(view.signed(-1250)).toBe("−$12.50")
  })
})
