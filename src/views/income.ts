import type { DatabaseSync } from "node:sqlite"

import { today } from "@/lib/dates"
import { toneAt } from "@/lib/parts"
import { listAccounts } from "@/server/accounts"
import { listMembers } from "@/server/household"
import {
  incomeYear,
  listJobs,
  listOtherIncome,
  type Totals,
} from "@/server/income"

const tone = toneAt

const incoming = (key: keyof Totals) =>
  key === "deposited" || key === "otherIncome"

export function incomeView(db: DatabaseSync, url: URL, on = today()) {
  const members = listMembers(db)
  const accounts = listAccounts(db, {
    kinds: ["checking", "savings", "brokerage", "retirement", "hsa"],
  })
  const into = (id: number | null) => {
    const name = accounts.find((a) => a.id === id)?.name
    return name ? `into ${name}` : "no account set"
  }
  const jobs = listJobs(db)
  const others = listOtherIncome(db)
  const year = Number(on.slice(0, 4))
  const result = incomeYear(db, year)
  const shared = { members, accounts }

  const totalRows: { label: string; key: keyof Totals; minus?: boolean }[] = [
    { label: "Gross pay", key: "gross" },
    { label: "Federal income tax", key: "federal", minus: true },
    { label: "Social Security", key: "socialSecurity", minus: true },
    { label: "Medicare", key: "medicare", minus: true },
    { label: "State tax", key: "state", minus: true },
    { label: "Local tax", key: "local", minus: true },
    { label: "Retirement contributions", key: "retirement", minus: true },
    { label: "HSA contributions", key: "hsa", minus: true },
    { label: "Other deductions", key: "otherDeductions", minus: true },
    { label: "Other income", key: "otherIncome" },
    { label: "Deposited", key: "deposited" },
    { label: "Employer contributions", key: "employer" },
  ]
  const visibleRows = totalRows.filter(
    (row) =>
      row.key === "gross" ||
      row.key === "deposited" ||
      result.household[row.key] !== 0
  )
  const showHousehold = result.byMember.length > 1
  const columns = [
    ...result.byMember.map(({ member, totals }) => ({
      key: String(member.id),
      label: member.name,
      totals,
    })),
    ...(showHousehold
      ? [{ key: "household", label: "Household", totals: result.household }]
      : []),
  ]
  const shownColumn = columns.some((c) => c.key === url.searchParams.get("who"))
    ? url.searchParams.get("who")!
    : (columns.at(-1)?.key ?? "")
  const sumRows = visibleRows.filter((row) => row.key !== "employer")
  const employerRow = visibleRows.find((row) => row.key === "employer")
  return {
    members,
    into,
    tone,
    jobs,
    others,
    year,
    result,
    columns,
    shownColumn,
    sumRows,
    employerRow,
    incoming,
    shared,
  }
}
