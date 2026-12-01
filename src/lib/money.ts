export type CentsPerMonth = number

const dollars = new Intl.NumberFormat("en-US", {
  style: "currency",
  currency: "USD",
})

const wholeDollars = new Intl.NumberFormat("en-US", {
  style: "currency",
  currency: "USD",
  maximumFractionDigits: 0,
})

export function formatMoney(
  cents: number,
  { whole = false }: { whole?: boolean } = {}
): string {
  const dollarAmount = whole ? Math.round(cents / 100) : cents / 100
  return (whole ? wholeDollars : dollars)
    .format(dollarAmount || 0)
    .replace("-", "\u2212")
}

export function toCents(amount: number): number {
  return Math.round(amount * 100)
}

export function centsToInput(cents: number | null | undefined): string {
  return cents === null || cents === undefined ? "" : (cents / 100).toFixed(2)
}

export function formatPercent(rate: number, digits = 2): string {
  return `${(rate * 100).toFixed(digits)}%`
}
