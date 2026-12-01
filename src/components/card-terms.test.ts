import { describe, expect, it } from "vitest"

import type { Card } from "@/server/cards"

import {
  bonusRows,
  bonusTerms,
  creditRows,
  creditTerms,
  newBonus,
  quarterOptions,
  toNumber,
} from "./card-terms"

describe("card terms", () => {
  it("offers the next four quarters, rolling into the next year", () => {
    expect(quarterOptions([], "2026-11-15")).toEqual([
      { value: "2026-4", label: "Q4 2026 only" },
      { value: "2027-1", label: "Q1 2027 only" },
      { value: "2027-2", label: "Q2 2027 only" },
      { value: "2027-3", label: "Q3 2027 only" },
    ])
  })

  it("keeps a bonus's past quarter on offer", () => {
    const options = quarterOptions(
      [{ ...newBonus(), when: "2025-2" }],
      "2026-11-15"
    )
    expect(options[0]).toEqual({ value: "2025-2", label: "Q2 2025 only" })
    expect(options).toHaveLength(5)
  })

  it.each([
    ["", null],
    ["  ", null],
    ["$1,500", 1500],
    ["3%", 3],
  ])("reads %j as %j", (input, value) => {
    expect(toNumber(input)).toBe(value)
  })

  it("sends a saved card's bonuses and credits back as entered", () => {
    const card = {
      bonuses: [
        {
          rewardCategoryId: 4,
          rate: 3,
          cap: 150_000,
          capPeriod: "quarter",
          condition: "",
          year: 2026,
          quarter: 4,
        },
        {
          rewardCategoryId: 2,
          rate: 2,
          cap: null,
          capPeriod: null,
          condition: "Online",
          year: null,
          quarter: null,
        },
      ],
      credits: [{ name: "Dining", annualValue: 12_000 }],
    } as unknown as Card

    expect(bonusRows(card)).toMatchObject([
      {
        rewardCategoryId: "4",
        rate: "3",
        cap: "1500.00",
        capPeriod: "quarter",
        condition: "",
        when: "2026-4",
      },
      {
        rewardCategoryId: "2",
        rate: "2",
        cap: "",
        capPeriod: "year",
        condition: "Online",
        when: "",
      },
    ])
    expect(bonusTerms(bonusRows(card))).toEqual([
      {
        rewardCategoryId: 4,
        rate: 3,
        cap: 1500,
        capPeriod: "quarter",
        condition: "",
        year: 2026,
        quarter: 4,
      },
      {
        rewardCategoryId: 2,
        rate: 2,
        cap: null,
        capPeriod: "year",
        condition: "Online",
        year: null,
        quarter: null,
      },
    ])
    expect(creditTerms(creditRows(card))).toEqual([
      { name: "Dining", annualValue: 120 },
    ])
  })

  it("starts with no rows for a new card", () => {
    expect(bonusRows(undefined)).toEqual([])
    expect(creditRows(undefined)).toEqual([])
    expect(bonusTerms([newBonus()])[0]).toMatchObject({
      rate: NaN,
      cap: null,
      year: null,
    })
  })
})
