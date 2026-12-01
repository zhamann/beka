export function formatDateTime(iso: string): string {
  const date = new Date(iso)
  const sameYear = date.getFullYear() === new Date().getFullYear()
  return date.toLocaleString("en-US", {
    month: "short",
    day: "numeric",
    year: sameYear ? undefined : "numeric",
    hour: "numeric",
    minute: "2-digit",
  })
}

export function today(now = new Date()): string {
  return toIsoDate(now)
}

export function toIsoDate(date: Date): string {
  const y = date.getFullYear()
  const m = String(date.getMonth() + 1).padStart(2, "0")
  const d = String(date.getDate()).padStart(2, "0")
  return `${y}-${m}-${d}`
}

export function parseIsoDate(iso: string): Date {
  return new Date(
    Number(iso.slice(0, 4)),
    Number(iso.slice(5, 7)) - 1,
    Number(iso.slice(8, 10))
  )
}

export function formatDate(iso: string): string {
  return parseIsoDate(iso).toLocaleDateString("en-US", { dateStyle: "medium" })
}

export function formatShortDate(iso: string): string {
  return parseIsoDate(iso).toLocaleDateString("en-US", {
    month: "short",
    day: "numeric",
  })
}

export function formatDayHeading(iso: string): string {
  const date = parseIsoDate(iso)
  return date.toLocaleDateString("en-US", {
    weekday: "short",
    month: "short",
    day: "numeric",
    year:
      date.getFullYear() === new Date().getFullYear() ? undefined : "numeric",
  })
}

export function daysBetween(from: string, to: string): number {
  return Math.round(
    (parseIsoDate(to).getTime() - parseIsoDate(from).getTime()) / 86_400_000
  )
}

export const ISO_DATE = /^\d{4}-\d{2}-\d{2}$/

export function age(days: number): string {
  if (days < 60) return `${days} day${days === 1 ? "" : "s"}`
  const months = Math.floor(days / 30.44)
  return `${months} month${months === 1 ? "" : "s"}`
}
