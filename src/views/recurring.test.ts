import { afterAll, beforeAll, describe, expect, it } from "vitest"

import { SAMPLE_DAY, sampleHousehold } from "./household.test-utils"
import { recurringView } from "./recurring"

let household: ReturnType<typeof sampleHousehold>
beforeAll(() => {
  household = sampleHousehold()
})
afterAll(() => household.close())

describe("the recurring page", () => {
  it("lists the largest monthly cost first and totals them", () => {
    const { active, total } = recurringView(household.db, SAMPLE_DAY)
    expect(active[0]!.name).toBe("Lakeview Mortgage")
    expect(active.map((payment) => payment.monthly)).toEqual(
      active.map((payment) => payment.monthly).toSorted((a, b) => b - a)
    )
    expect(total).toBe(active.reduce((sum, p) => sum + p.monthly, 0))
  })

  it("splits the total by category, folding small ones together", () => {
    const { byCategory, total } = recurringView(household.db, SAMPLE_DAY)
    expect(byCategory.at(-1)).toMatchObject({
      label: "Everything else",
      fill: "bg-muted-foreground",
    })
    expect(byCategory.map((part) => part.tone)).toEqual([1, 2, 3])
    expect(byCategory.reduce((sum, part) => sum + part.amount, 0)).toBe(total)
  })

  it("keeps a name's last word with its chevron", () => {
    const { lastWord, leadingWords } = recurringView(household.db, SAMPLE_DAY)
    expect(leadingWords("Netflix Premium")).toBe("Netflix ")
    expect(lastWord("Netflix Premium")).toBe("Premium")
    expect(leadingWords("Netflix")).toBe("")
  })
})
