import { quarterOf, type CapPeriod } from "@/lib/cards"
import { centsToInput } from "@/lib/money"
import type { Card } from "@/server/cards"

export interface BonusRow {
  key: number
  rewardCategoryId: string
  rate: string
  cap: string
  capPeriod: CapPeriod
  condition: string
  when: string
}

export interface CreditRow {
  key: number
  name: string
  annualValue: string
}

let nextKey = 0

export const MONTHS = Array.from({ length: 12 }, (_, i) => ({
  value: i + 1,
  label: new Date(2000, i, 1).toLocaleString("en-US", { month: "long" }),
}))

const quarterOption = (year: number | string, quarter: number | string) => ({
  value: `${year}-${quarter}`,
  label: `Q${quarter} ${year} only`,
})

export function quarterOptions(
  bonuses: BonusRow[],
  on: string
): { value: string; label: string }[] {
  let { year, quarter } = quarterOf(on)
  const quarters = Array.from({ length: 4 }, () => {
    const option = quarterOption(year, quarter)
    quarter = quarter === 4 ? 1 : quarter + 1
    if (quarter === 1) year += 1
    return option
  })
  for (const bonus of bonuses) {
    if (bonus.when && !quarters.some((q) => q.value === bonus.when)) {
      const [bonusYear = "", bonusQuarter = ""] = bonus.when.split("-")
      quarters.unshift(quarterOption(bonusYear, bonusQuarter))
    }
  }
  return quarters
}

export const toNumber = (value: string) =>
  value.trim() === "" ? null : Number(value.replace(/[$,%\s]/g, ""))

export const bonusRows = (card: Card | undefined): BonusRow[] =>
  card?.bonuses.map((bonus) => ({
    key: nextKey++,
    rewardCategoryId: String(bonus.rewardCategoryId),
    rate: String(bonus.rate),
    cap: centsToInput(bonus.cap),
    capPeriod: bonus.capPeriod ?? "year",
    condition: bonus.condition,
    when: bonus.year === null ? "" : `${bonus.year}-${bonus.quarter}`,
  })) ?? []

export const creditRows = (card: Card | undefined): CreditRow[] =>
  card?.credits.map((credit) => ({
    key: nextKey++,
    name: credit.name,
    annualValue: centsToInput(credit.annualValue),
  })) ?? []

export const newBonus = (): BonusRow => ({
  key: nextKey++,
  rewardCategoryId: "",
  rate: "",
  cap: "",
  capPeriod: "year",
  condition: "",
  when: "",
})

export const newCredit = (): CreditRow => ({
  key: nextKey++,
  name: "",
  annualValue: "",
})

export const bonusTerms = (rows: BonusRow[]) =>
  rows.map((row) => {
    const [year, quarter] = row.when
      ? row.when.split("-").map(Number)
      : [null, null]
    return {
      rewardCategoryId: Number(row.rewardCategoryId),
      rate: toNumber(row.rate) ?? NaN,
      cap: toNumber(row.cap),
      capPeriod: row.capPeriod,
      condition: row.condition,
      year,
      quarter,
    }
  })

export const creditTerms = (rows: CreditRow[]) =>
  rows.map((row) => ({
    name: row.name,
    annualValue: toNumber(row.annualValue) ?? NaN,
  }))
