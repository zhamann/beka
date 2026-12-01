import { describe, expect, it } from "vitest"

import type { Job } from "@/server/income"

import {
  deductionSummary,
  dollars,
  jobDraft,
  jobPayload,
  newContribution,
  newDeduction,
  removeRow,
  retypeContribution,
  retypeDeduction,
  taxSummary,
  updateRow,
  w4Summary,
} from "./job-draft"

const job: Job = {
  id: 7,
  memberId: 2,
  memberName: "Sam",
  employer: "Acme",
  pay: { type: "salary", annual: 9_500_000 },
  schedule: { kind: "semimonthly", days: [15, 31] },
  businessDayRule: "next",
  w4: {
    filingStatus: "married_jointly",
    multipleJobs: false,
    dependentsAmount: 200_000,
    otherIncome: 0,
    deductions: 0,
    extraWithholding: 2_500,
  },
  stateTax: { mode: "percent", value: 4.7, bonusPercent: null },
  localTax: { mode: "amount", value: 1_250, bonusPercent: 2 },
  deductions: [
    {
      name: "401(k)",
      type: "traditional_401k",
      treatment: "pretax_income",
      mode: "percent",
      value: 6,
      appliesToBonus: true,
      hsaCoverage: "self",
    },
  ],
  employerContributions: [
    { name: "Match", type: "retirement_match", mode: "percent", value: 4 },
  ],
  bonus: {
    mode: "amount",
    value: 500_000,
    schedule: { kind: "yearly", month: 3, day: 15 },
    withPaycheck: true,
  },
  depositAccountId: 3,
  splits: [{ accountId: 4, mode: "amount", value: 10_000 }],
}

describe("job drafts", () => {
  it("sends a saved job back in dollars, as the form shows it", () => {
    expect(jobPayload(jobDraft(job, 1))).toEqual({
      memberId: 2,
      employer: "Acme",
      pay: { type: "salary", annual: 95_000 },
      schedule: { kind: "semimonthly", days: [15, 31] },
      businessDayRule: "next",
      w4: {
        filingStatus: "married_jointly",
        multipleJobs: false,
        dependentsAmount: 2_000,
        otherIncome: 0,
        deductions: 0,
        extraWithholding: 25,
      },
      stateTax: { mode: "percent", value: 4.7, bonusPercent: null },
      localTax: { mode: "amount", value: 12.5, bonusPercent: 2 },
      deductions: [
        {
          name: "401(k)",
          type: "traditional_401k",
          treatment: "pretax_income",
          mode: "percent",
          value: 6,
          appliesToBonus: true,
          hsaCoverage: "self",
        },
      ],
      employerContributions: [
        { name: "Match", type: "retirement_match", mode: "percent", value: 4 },
      ],
      bonus: {
        mode: "amount",
        value: 5_000,
        schedule: { kind: "yearly", month: 3, day: 15 },
        withPaycheck: true,
      },
      depositAccountId: 3,
      splits: [{ accountId: 4, mode: "amount", value: 100 }],
    })
  })

  it("starts a new job as a salary for the first person", () => {
    const draft = jobDraft(undefined, 5)
    expect(draft).toMatchObject({
      memberId: "5",
      payType: "salary",
      hours: "80",
      overtime: "0",
      rule: "previous",
      filingStatus: "",
      hasBonus: false,
      depositAccountId: "",
    })
    expect(
      jobPayload({ ...draft, payType: "hourly", rate: "20", hours: "80" })
    ).toMatchObject({
      pay: { type: "hourly", rate: 20, hoursPerPeriod: 80, overtimeHours: 0 },
      stateTax: null,
      bonus: null,
      depositAccountId: null,
    })
  })

  it.each([
    ["95000", "95,000.00"],
    ["$1,234.5", "1,234.50"],
    ["", ""],
    ["abc", "abc"],
  ])("formats %j as %j", (input, shown) => {
    expect(dollars(input)).toBe(shown)
  })

  it("summarizes each folded section", () => {
    const draft = jobDraft(job, 1)
    expect(w4Summary(draft)).toBe("Married filing jointly, with adjustments")
    expect(taxSummary(draft)).toBe("State tax and local tax")
    expect(deductionSummary(draft)).toBe("1 deduction, 1 employer contribution")

    const blank = jobDraft(undefined, 1)
    expect(w4Summary({ ...blank, multipleJobs: true })).toBe(
      "Filing status not chosen, Step 2 checked"
    )
    expect(taxSummary(blank)).toBe("None")
    expect(
      deductionSummary({
        ...blank,
        deductions: [newDeduction(), newDeduction()],
      })
    ).toBe("2 deductions")
  })

  it("renames a row on a new type only while it has the type's name", () => {
    const deduction = newDeduction()
    expect(retypeDeduction(deduction, "hsa")).toEqual({
      type: "hsa",
      name: "HSA",
      appliesToBonus: true,
    })
    expect(
      retypeDeduction({ ...deduction, name: "Plan" }, "other")
    ).toMatchObject({ name: "Plan", appliesToBonus: false })
    expect(retypeContribution(newContribution(), "hsa")).toMatchObject({
      type: "hsa",
    })
  })

  it("changes and removes rows by key", () => {
    const rows = [newDeduction(), newDeduction()]
    const [first, second] = rows
    expect(
      updateRow(rows, second?.key ?? -1, { name: "Dental" })[1]?.name
    ).toBe("Dental")
    expect(removeRow(rows, first?.key ?? -1)).toEqual([second])
  })
})
