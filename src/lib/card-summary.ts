import { REWARDS_CURRENCY_LABELS } from "@/lib/cards"
import { formatMoney, formatPercent } from "@/lib/money"
import type { Card } from "@/server/cards"

export const bonusNote = (bonus: Card["bonuses"][number]) =>
  [
    bonus.year !== null && `Q${bonus.quarter} ${bonus.year}`,
    bonus.cap !== null &&
      `up to ${formatMoney(bonus.cap, { whole: true })} a ${bonus.capPeriod}`,
    bonus.condition && bonus.condition.toLowerCase(),
  ]
    .filter(Boolean)
    .join(", ")

export function cardDetails(card: Card): string[] {
  const credits = card.credits.reduce(
    (sum, credit) => sum + credit.annualValue,
    0
  )
  return [
    `${REWARDS_CURRENCY_LABELS[card.rewardsCurrency]}${
      card.rewardsCurrency === "cash" ? "" : ` at ${card.pointValue}¢ each`
    }`,
    card.annualFee > 0
      ? `${formatMoney(card.annualFee)} annual fee${
          credits > 0 ? ` (${formatMoney(credits)} in credits)` : ""
        }`
      : "no annual fee",
    card.foreignTransactionFee
      ? "charges foreign transaction fees"
      : "no foreign transaction fees",
    card.apr !== null && `${formatPercent(card.apr)} APR`,
    card.creditLimit !== null &&
      `${formatMoney(card.creditLimit, { whole: true })} limit`,
  ].filter((detail) => typeof detail === "string")
}
