export const REWARDS_CURRENCIES = ["cash", "points", "miles"] as const

export type RewardsCurrency = (typeof REWARDS_CURRENCIES)[number]

export const REWARDS_CURRENCY_LABELS: Record<RewardsCurrency, string> = {
  cash: "Cash back",
  points: "Points",
  miles: "Miles",
}

export const CAP_PERIODS = ["month", "quarter", "year"] as const

export type CapPeriod = (typeof CAP_PERIODS)[number]

export function formatRate(rate: number, currency: RewardsCurrency): string {
  const value = +rate.toFixed(2)
  return currency === "cash" ? `${value}%` : `${value}x`
}

export function effectiveReturn(rate: number, pointValue: number): number {
  return rate * pointValue
}

export function quarterOf(iso: string): { year: number; quarter: number } {
  return {
    year: Number(iso.slice(0, 4)),
    quarter: Math.ceil(Number(iso.slice(5, 7)) / 3),
  }
}
