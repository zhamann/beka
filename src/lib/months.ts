export const firstDayOf = (month: string) =>
  new Date(Number(month.slice(0, 4)), Number(month.slice(5, 7)) - 1, 1)

export function formatMonth(
  month: string,
  style: "short" | "long" = "short"
): string {
  return firstDayOf(month).toLocaleString("en-US", {
    month: style,
    year: "numeric",
  })
}

export function monthAbbreviation(month: string): string {
  return firstDayOf(month).toLocaleString("en-US", { month: "short" })
}
