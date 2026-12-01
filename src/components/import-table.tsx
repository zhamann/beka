import { categoryHelps, shownDate } from "@/components/import-review"
import { Badge } from "@/components/ui/badge"
import { Checkbox } from "@/components/ui/checkbox"
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select"
import {
  Table,
  TableBody,
  TableCell,
  TableHead,
  TableHeader,
  TableRow,
} from "@/components/ui/table"
import { formatShortDate } from "@/lib/dates"
import { formatMoney } from "@/lib/money"
import type { Category } from "@/server/categories"
import type { PreviewRow } from "@/server/imports"

type Mark = (line: number, on: boolean) => void

export interface RowChoices {
  categories: Category[]
  unknownAccounts: string[]
  leftOut: Set<number>
  unflagged: Set<number>
  keepPossible: Set<number>
  onCategory: (line: number, categoryId: number) => void
  onLeaveOut: Mark
  onRecurring: Mark
  onKeepPossible: Mark
}

function CategorySelect({
  row,
  categories,
  onCategory,
}: {
  row: PreviewRow
  categories: Category[]
  onCategory: RowChoices["onCategory"]
}) {
  return (
    <NativeSelect
      aria-label={`Category for line ${row.line}`}
      className="w-full"
      value={row.categoryId ?? ""}
      onChange={(event) => onCategory(row.line, Number(event.target.value))}
    >
      {row.categoryId === null && (
        <NativeSelectOption value="">Choose…</NativeSelectOption>
      )}
      {categories.map((category) => (
        <NativeSelectOption key={category.id} value={category.id}>
          {category.name}
        </NativeSelectOption>
      ))}
    </NativeSelect>
  )
}

function RowNotes({ row, choices }: { row: PreviewRow; choices: RowChoices }) {
  return (
    <>
      {row.errors.map((message) => (
        <span key={message} className="text-sm text-destructive">
          {message}
        </span>
      ))}
      {row.errors.length > 0 && (
        <label className="flex items-center gap-2 text-sm">
          <Checkbox
            checked={choices.leftOut.has(row.line)}
            onCheckedChange={(on) => choices.onLeaveOut(row.line, on)}
          />
          Leave this row out, or fix line {row.line} in the file and choose it
          again
        </label>
      )}
      {row.accountId === null &&
        choices.unknownAccounts.includes(row.account) && (
          <a
            href="#unknown-accounts"
            className="text-sm text-primary underline"
          >
            Choose its account above
          </a>
        )}
      {row.usualCategory && (
        <span className="text-sm text-muted-foreground">
          Usually {row.usualCategory}
        </span>
      )}
      {row.recurring && (
        <label className="flex items-center gap-2 text-sm text-muted-foreground">
          <Checkbox
            checked={!choices.unflagged.has(row.line)}
            onCheckedChange={(on) => choices.onRecurring(row.line, on)}
          />
          Recurring: {row.recurring.name}
        </label>
      )}
      {row.duplicate && <Badge variant="outline">Already imported</Badge>}
      {row.possibleDuplicate && (
        <span className="flex flex-col gap-1 text-sm">
          <span className="text-muted-foreground">
            A {row.merchant} charge for this amount on this day is already
            imported, with a different bank description. It's skipped unless you
            keep it.
          </span>
          <label className="flex items-center gap-2">
            <Checkbox
              checked={choices.keepPossible.has(row.line)}
              onCheckedChange={(on) => choices.onKeepPossible(row.line, on)}
            />
            Import it anyway
          </label>
        </span>
      )}
    </>
  )
}

function ImportRow({ row, choices }: { row: PreviewRow; choices: RowChoices }) {
  const categorySelect = categoryHelps(row) && (
    <CategorySelect
      row={row}
      categories={choices.categories}
      onCategory={choices.onCategory}
    />
  )
  return (
    <TableRow>
      <TableCell className="hidden align-top text-muted-foreground @xl:table-cell">
        {row.line}
      </TableCell>
      <TableCell className="whitespace-normal">
        <div className="flex flex-col gap-1">
          <span>
            <span className="text-muted-foreground @xl:hidden">
              Line {row.line}:{" "}
            </span>
            {row.merchant || "—"}
            <span className="text-muted-foreground">
              {", "}
              {shownDate(row) ? formatShortDate(row.date) : row.date}
              {", "}
              {row.account}
            </span>
          </span>
          {(row.description || row.notes) && (
            <span className="text-sm break-words text-muted-foreground">
              {[row.description, row.notes].filter(Boolean).join(", ")}
            </span>
          )}
          <RowNotes row={row} choices={choices} />
          <div className="pt-1 @2xl:hidden">{categorySelect}</div>
        </div>
      </TableCell>
      <TableCell className="text-right align-top tabular-nums">
        {row.errors.some((e) => e.includes("isn't an amount")) ? (
          <span className="text-muted-foreground">—</span>
        ) : (
          formatMoney(row.amount)
        )}
      </TableCell>
      <TableCell className="hidden align-top @2xl:table-cell">
        {categorySelect}
      </TableCell>
    </TableRow>
  )
}

export function ImportTable({
  rows,
  choices,
}: {
  rows: PreviewRow[]
  choices: RowChoices
}) {
  return (
    <Table>
      <TableHeader>
        <TableRow>
          <TableHead className="hidden w-14 @xl:table-cell">Line</TableHead>
          <TableHead>Transaction</TableHead>
          <TableHead className="text-right">Amount</TableHead>
          <TableHead className="hidden w-56 @2xl:table-cell">
            Category
          </TableHead>
        </TableRow>
      </TableHeader>
      <TableBody>
        {rows.map((row) => (
          <ImportRow key={row.line} row={row} choices={choices} />
        ))}
      </TableBody>
    </Table>
  )
}
