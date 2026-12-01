import { describe, expect, it } from "vitest"

import { bonusNote } from "./card-summary"

const bonus = {
  rewardCategoryId: 1,
  rewardCategoryName: "Groceries",
  rate: 6,
  cap: null,
  capPeriod: null,
  condition: "",
  year: null,
  quarter: null,
}

describe("a bonus's fine print", () => {
  it("is empty for a plain bonus", () => {
    expect(bonusNote(bonus)).toBe("")
  })

  it("names the quarter, the cap and the condition", () => {
    expect(
      bonusNote({
        ...bonus,
        year: 2026,
        quarter: 4,
        cap: 1_500_00,
        capPeriod: "quarter",
        condition: "Online Only",
      })
    ).toBe("Q4 2026, up to $1,500 a quarter, online only")
  })
})
