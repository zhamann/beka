import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { SAMPLE_DAY, sampleHousehold } from "./household.test-utils"
import { cardsView } from "./cards"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("which card to use", () => {
  it("ends with everything else, naming the categories it covers", () => {
    const { rows } = cardsView(household.db, SAMPLE_DAY)
    const last = rows.at(-1)!
    expect(last.category).toBe("Everything else")
    expect(last.when).toMatch(/^Including /)
  })

  it("follows a capped bonus with the card for after the cap", () => {
    const { rows } = cardsView(household.db, SAMPLE_DAY)
    const groceries = rows.findIndex((row) => row.category === "Groceries")
    expect(rows[groceries]!.when).toMatch(/^Up to /)
    expect(rows[groceries + 1]).toMatchObject({
      category: "",
      when: "After the cap",
    })
  })
})
