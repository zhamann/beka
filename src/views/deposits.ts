import type { DatabaseSync } from "node:sqlite"

import { today } from "@/lib/dates"
import { parseYear } from "@/lib/income"
import { formatMoney } from "@/lib/money"
import { checkDeposits, type DepositCheck } from "@/server/deposit-matching"
import { incomeYear, listJobs, type Deposit } from "@/server/income"

const label = (deposit: Deposit) =>
  deposit.source.kind === "job" ? deposit.source.employer : deposit.source.name

const notes = (deposit: Deposit) => {
  if (deposit.source.kind !== "job") return []
  const { paycheck } = deposit.source
  return [
    paycheck.bonus > 0 && (paycheck.regular > 0 ? "Includes bonus" : "Bonus"),
    paycheck.limited.length > 0 &&
      `${paycheck.limited.join(", ")} limit reached`,
  ].filter((note): note is string => Boolean(note))
}

const destinations = (deposit: Deposit) =>
  deposit.parts
    .map((part) =>
      deposit.parts.length > 1
        ? `${part.accountName ?? "no account"} ${formatMoney(part.amount)}`
        : (part.accountName ?? "no account set")
    )
    .join(", ")

export function depositsView(db: DatabaseSync, url: URL, on = today()) {
  const thisYear = Number(on.slice(0, 4))
  const year = parseYear(url.searchParams.get("year"), thisYear)
  const result = incomeYear(db, year)
  const found = checkDeposits(db, result.deposits, on)
  const checks = new Map(
    result.deposits.flatMap((deposit, index): [Deposit, DepositCheck][] => {
      const check = found[index]
      return check ? [[deposit, check]] : []
    })
  )
  const checkNote = (deposit: Deposit) => {
    const check = checks.get(deposit)
    if (check?.status === "upcoming")
      return { text: "Expected", found: true, expected: true }
    if (!check || check.status === "unknown") return undefined
    if (check.status === "missing")
      return { text: "Not found in transactions", found: false }
    if (Math.abs(check.difference) < 100)
      return { text: "Received", found: true }
    return {
      text: `Received ${formatMoney(check.amount)}, ${formatMoney(Math.abs(check.difference))} ${check.difference > 0 ? "more" : "less"} than expected`,
      found: true,
    }
  }
  const biweeklyJobs = new Set(
    listJobs(db)
      .filter((job) => job.schedule.kind === "biweekly")
      .map((job) => job.id)
  )

  const months = Array.from({ length: 12 }, (_, index) => {
    const prefix = `${year}-${String(index + 1).padStart(2, "0")}`
    const deposits = result.deposits.filter((d) => d.date.startsWith(prefix))
    const biweeklyCounts = new Map<number, number>()
    for (const d of deposits) {
      if (
        d.source.kind === "job" &&
        d.source.paycheck.regular > 0 &&
        biweeklyJobs.has(d.source.jobId)
      ) {
        biweeklyCounts.set(
          d.source.jobId,
          (biweeklyCounts.get(d.source.jobId) ?? 0) + 1
        )
      }
    }
    const monthNotes = deposits.flatMap((deposit) => {
      const note = checkNote(deposit)
      return note && !("expected" in note) ? [note] : []
    })
    return {
      id: `month-${prefix}`,
      current: prefix === on.slice(0, 7),
      short: new Date(year, index, 1).toLocaleString("en-US", {
        month: "short",
      }),
      label: new Date(year, index, 1).toLocaleString("en-US", {
        month: "long",
      }),
      checked: monthNotes.length,
      found: monthNotes.filter((note) => note.found).length,
      expected: deposits.filter((d) => checks.get(d)?.status === "upcoming")
        .length,
      settled:
        monthNotes.length === deposits.length &&
        monthNotes.every((note) => note.found),
      deposits,
      total: deposits.reduce((sum, d) => sum + d.amount, 0),
      threePaychecks: [...biweeklyCounts.values()].some((count) => count >= 3),
    }
  }).filter((month) => month.deposits.length > 0)
  const earlier = months.filter((month) => month.settled && !month.current)
  const upcoming = months.filter((month) => !month.settled || month.current)

  const yearLink = (y: number) =>
    y === thisYear ? "/income/deposits" : `/income/deposits?year=${y}`
  return {
    thisYear,
    year,
    checkNote,
    months,
    earlier,
    upcoming,
    label,
    notes,
    destinations,
    yearLink,
  }
}
