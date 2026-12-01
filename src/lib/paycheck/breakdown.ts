import type { Paycheck } from "./paycheck"

export interface BreakdownRow {
  label: string
  amount: number
  heading: string | undefined
}

function linesOf(paycheck: Paycheck) {
  const taxes = [
    ["Federal income tax", paycheck.taxes.federal],
    ["Social Security", paycheck.taxes.socialSecurity],
    ["Medicare", paycheck.taxes.medicare],
    ["State tax", paycheck.taxes.state],
    ["Local tax", paycheck.taxes.local],
  ] as const
  return [
    ...paycheck.pretax.map((line) => ({
      label: line.name,
      amount: -line.amount,
      group: "Before taxes",
    })),
    ...taxes
      .filter(([, amount]) => amount > 0)
      .map(([label, amount]) => ({ label, amount: -amount, group: "Taxes" })),
    ...paycheck.posttax.map((line) => ({
      label: line.name,
      amount: -line.amount,
      group: "After taxes",
    })),
  ]
}

export function breakdownRows(paycheck: Paycheck): BreakdownRow[] {
  return linesOf(paycheck).map(({ label, amount, group }, index, lines) => ({
    label,
    amount,
    heading: lines[index - 1]?.group === group ? undefined : group,
  }))
}
