import { describe, expect, it } from "vitest"

import { breakdownRows } from "./breakdown"
import type { Paycheck } from "./paycheck"

const paycheck: Paycheck = {
  jobId: 1,
  date: "2026-11-13",
  regular: 2_500_00,
  bonus: 0,
  gross: 2_500_00,
  pretax: [
    { name: "401(k)", type: "traditional_401k", amount: 150_00 },
    { name: "Medical", type: "medical", amount: 80_00 },
  ],
  taxes: {
    federal: 210_00,
    socialSecurity: 155_00,
    medicare: 36_25,
    state: 0,
    local: 0,
  },
  posttax: [{ name: "Roth IRA", type: "other", amount: 50_00 }],
  employer: [],
  net: 1_818_75,
  limited: [],
}

describe("a paycheck's breakdown", () => {
  it("lists each line as money out, headed once per group", () => {
    expect(breakdownRows(paycheck)).toEqual([
      { label: "401(k)", amount: -150_00, heading: "Before taxes" },
      { label: "Medical", amount: -80_00, heading: undefined },
      { label: "Federal income tax", amount: -210_00, heading: "Taxes" },
      { label: "Social Security", amount: -155_00, heading: undefined },
      { label: "Medicare", amount: -36_25, heading: undefined },
      { label: "Roth IRA", amount: -50_00, heading: "After taxes" },
    ])
  })

  it("leaves out taxes that come to nothing", () => {
    const labels = breakdownRows(paycheck).map((row) => row.label)
    expect(labels).not.toContain("State tax")
    expect(labels).not.toContain("Local tax")
  })
})
