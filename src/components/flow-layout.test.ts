import { describe, expect, it } from "vitest"

import { flowLayout } from "./flow-layout"

const sources = (amounts: number[]) =>
  amounts.map((amount, index) => ({ label: `Source ${index + 1}`, amount }))

describe("the income flow", () => {
  it("folds sources past the fourth into one band", () => {
    const layout = flowLayout({
      income: 600,
      sources: sources([100, 100, 100, 100, 100, 100]),
      parts: [{ label: "Spending", amount: 600, tone: "spending" }],
    })
    expect(layout.left.nodes.map((node) => node.item.label)).toEqual([
      "Source 1",
      "Source 2",
      "Source 3",
      "Source 4",
      "2 more",
    ])
    expect(layout.left.nodes.at(-1)?.item.amount).toBe(200)
    expect(layout.sourceBands).toHaveLength(5)
  })

  it("leaves out parts at or under zero", () => {
    const layout = flowLayout({
      income: 500,
      sources: sources([500]),
      parts: [
        { label: "Recurring", amount: 300, tone: "recurring" },
        { label: "Left over", amount: -20, tone: "left-over" },
      ],
    })
    expect(layout.right.nodes.map((node) => node.item.label)).toEqual([
      "Recurring",
    ])
  })

  it("draws parts as thick as income allows when they need more", () => {
    const layout = flowLayout({
      income: 100,
      sources: sources([100]),
      parts: [
        { label: "Recurring", amount: 150, tone: "recurring" },
        { label: "Spending", amount: 50, tone: "spending" },
      ],
    })
    const [recurring, spending] = layout.right.nodes
    expect(recurring!.height).toBeGreaterThan(spending!.height)
    expect(layout.incomeHeight).toBeLessThan(
      recurring!.height + spending!.height
    )
  })
})
