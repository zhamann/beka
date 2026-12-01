import { IconAlertTriangle, IconFileUpload } from "@tabler/icons-react"
import { actions } from "astro:actions"
import {
  useEffect,
  useEffectEvent,
  useMemo,
  useRef,
  useState,
  useTransition,
} from "react"
import { toast } from "sonner"

import {
  count,
  DRAFT_KEY,
  importedMessage,
  importedRows,
  importLabel,
  PAGE,
  readDraft,
  resolveRows,
  review,
  toggled,
  type Draft,
  type Review,
} from "@/components/import-review"
import { ImportTable } from "@/components/import-table"
import {
  UnknownAccounts,
  UnknownCategories,
} from "@/components/import-unknowns"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Button } from "@/components/ui/button"
import { FieldError } from "@/components/ui/field"
import type { AccountKind } from "@/lib/accounts"
import { formatShortDate } from "@/lib/dates"
import { formatMoney } from "@/lib/money"
import { inSessionStorage } from "@/lib/storage"
import { reloadWith } from "@/lib/reload"
import type { Account } from "@/server/accounts"
import type { Category } from "@/server/categories"
import type { Preview } from "@/server/imports"

function ImportSummary({
  total,
  review: { ready, possible, duplicates, problems, ...totals },
}: {
  total: number
  review: Review
}) {
  const { firstDate, lastDate, moneyIn, moneyOut } = totals
  return (
    <>
      <div className="flex flex-wrap gap-2">
        <Badge variant="secondary">{count(total, "row")}</Badge>
        <Badge>{count(ready.length, "new transaction")}</Badge>
        {possible.length > 0 && (
          <Badge variant="outline">
            {count(possible.length, "possible duplicate")}
          </Badge>
        )}
        {duplicates.length > 0 && (
          <Badge variant="outline">
            {count(duplicates.length, "duplicate")} to skip
          </Badge>
        )}
        {problems.length > 0 && (
          <Badge variant="destructive">
            {count(problems.length, "row")} to fix
          </Badge>
        )}
      </div>
      {ready.length > 0 && (
        <p className="text-sm text-muted-foreground">
          New transactions{" "}
          {firstDate === lastDate
            ? `on ${formatShortDate(firstDate)}`
            : `from ${formatShortDate(firstDate)} to ${formatShortDate(lastDate)}`}
          :{" "}
          {[
            moneyIn > 0 && `${formatMoney(moneyIn)} in`,
            moneyOut < 0 && `${formatMoney(-moneyOut)} out`,
            moneyIn > 0 &&
              moneyOut < 0 &&
              `${formatMoney(moneyIn + moneyOut)} net`,
          ]
            .filter(Boolean)
            .join(", ")}
          .
        </p>
      )}
    </>
  )
}

export function ImportUploader({
  categories: initialCategories,
  accounts: initialAccounts,
}: {
  categories: Category[]
  accounts: Pick<Account, "id" | "name">[]
}) {
  const [accounts, setAccounts] = useState(initialAccounts)
  const fileInput = useRef<HTMLInputElement>(null)
  const [file, setFile] = useState<{ name: string; text: string }>()
  const [preview, setPreview] = useState<Preview>()
  const [categories, setCategories] = useState(initialCategories)
  const [overrides, setOverrides] = useState<Record<number, number>>(
    () => readDraft()?.overrides ?? {}
  )
  const [accountFor, setAccountFor] = useState<Record<string, number>>(
    () => readDraft()?.accountFor ?? {}
  )
  const [shown, setShown] = useState(PAGE)
  const [showAll, setShowAll] = useState(false)
  const [keepPossible, setKeepPossible] = useState<Set<number>>(
    () => new Set(readDraft()?.keepPossible)
  )
  const [leftOut, setLeftOut] = useState<Set<number>>(
    () => new Set(readDraft()?.leftOut)
  )
  const [unflagged, setUnflagged] = useState<Set<number>>(
    () => new Set(readDraft()?.unflagged)
  )
  const [error, setError] = useState<string>()
  const [restored, setRestored] = useState(false)
  const [pending, startTransition] = useTransition()

  function load(name: string, text: string, keep = false) {
    setError(undefined)
    startTransition(async () => {
      const { data, error: failure } = await actions.previewImport({
        csv: text,
      })
      if (failure) return setError(failure.message)
      setFile({ name, text })
      setPreview(data)
      if (keep) return
      setKeepPossible(new Set())
      setLeftOut(new Set())
      setOverrides({})
      setAccountFor({})
      setUnflagged(new Set())
      setShowAll(false)
      setShown(PAGE)
    })
  }

  const restoreDraft = useEffectEvent(() => {
    const draft = readDraft()
    if (!draft) return
    setRestored(true)
    load(draft.name, draft.text, true)
  })

  useEffect(() => {
    queueMicrotask(() => restoreDraft())
  }, [])
  useEffect(() => {
    if (!file) return
    inSessionStorage((storage) =>
      storage.setItem(
        DRAFT_KEY,
        JSON.stringify({
          ...file,
          overrides,
          accountFor,
          unflagged: [...unflagged],
          leftOut: [...leftOut],
          keepPossible: [...keepPossible],
        } satisfies Draft)
      )
    )
  }, [file, overrides, accountFor, unflagged, leftOut, keepPossible])

  function discard() {
    inSessionStorage((storage) => storage.removeItem(DRAFT_KEY))
    setFile(undefined)
    setPreview(undefined)
    setOverrides({})
    setAccountFor({})
    setUnflagged(new Set())
    setKeepPossible(new Set())
    setRestored(false)
    if (fileInput.current) fileInput.current.value = ""
  }

  async function pick(picked: File | undefined) {
    if (!picked) return
    try {
      load(picked.name, await picked.text())
    } catch {
      setError("That file couldn't be read. Try choosing it again.")
    }
  }

  function createAccount(name: string, kind: AccountKind) {
    startTransition(async () => {
      const { data, error: failure } = await actions.createAccount({
        name,
        kind,
        subtype: "",
        institution: "",
        last4: "",
        ownerId: null,
        notes: "",
        balance: null,
      })
      if (failure) return setError(failure.message)
      setAccounts((list) =>
        [...list, { id: data.id, name: data.name }].toSorted((a, b) =>
          a.name.localeCompare(b.name)
        )
      )
      setAccountFor((current) => ({ ...current, [name]: data.id }))
      toast.success(`Added ${data.name}`)
    })
  }

  function createCategory(name: string) {
    startTransition(async () => {
      const { data, error: failure } = await actions.createCategory({
        name,
        type: "spending",
        hidden: false,
      })
      if (failure) return setError(failure.message)
      setCategories((list) =>
        [...list, data].toSorted((a, b) => a.name.localeCompare(b.name))
      )
      if (file) load(file.name, file.text, true)
    })
  }

  const rows = useMemo(
    () => resolveRows(preview, { overrides, accountFor, categories, accounts }),
    [preview, overrides, categories, accountFor, accounts]
  )
  const summary = review(rows, preview?.unknownCategories ?? [], {
    leftOut,
    keepPossible,
  })
  const { problems, ready, flagged } = summary
  const listed = showAll ? rows : flagged

  function importRows() {
    if (!file) return
    startTransition(async () => {
      const { data, error: failure } = await actions.importTransactions({
        fileName: file.name,
        rows: importedRows(rows, { keepPossible, unflagged }),
      })
      if (failure) return setError(failure.message)
      inSessionStorage((storage) => storage.removeItem(DRAFT_KEY))
      reloadWith(
        importedMessage(data.added, data.skipped),
        undefined,
        data.importId === null
          ? undefined
          : { action: "undoImport", input: { id: data.importId } }
      )
    })
  }

  return (
    <div className="flex flex-col gap-4">
      <input
        ref={fileInput}
        type="file"
        accept=".csv,text/csv"
        aria-label="CSV file to import"
        className="sr-only"
        tabIndex={-1}
        aria-hidden
        onChange={(event) => {
          void pick(event.target.files?.[0])
          event.target.value = ""
        }}
      />
      <div className="flex flex-wrap items-center gap-3">
        <Button onClick={() => fileInput.current?.click()} disabled={pending}>
          <IconFileUpload />
          {file ? "Choose another file" : "Choose a CSV file"}
        </Button>
        {file && (
          <>
            <span className="text-sm text-muted-foreground">
              {file.name}
              {restored && ", picked up where you left off"}
            </span>
            <Button variant="ghost" size="sm" onClick={discard}>
              Discard
            </Button>
          </>
        )}
      </div>
      {error && <FieldError>{error}</FieldError>}
      {preview?.fileError && (
        <Alert variant="destructive">
          <IconAlertTriangle />
          <AlertTitle>This file can't be imported</AlertTitle>
          <AlertDescription className="break-words">
            {preview.fileError}
          </AlertDescription>
        </Alert>
      )}
      {preview && !preview.fileError && (
        <>
          <ImportSummary total={rows.length} review={summary} />
          {summary.unresolvedCategories.length > 0 && (
            <UnknownCategories
              names={summary.unresolvedCategories}
              pending={pending}
              onCreate={createCategory}
            />
          )}
          {preview.unknownAccounts.length > 0 && (
            <UnknownAccounts
              names={preview.unknownAccounts}
              accounts={accounts}
              accountFor={accountFor}
              pending={pending}
              onCreate={createAccount}
              onChoose={(name, accountId) =>
                setAccountFor((current) => ({ ...current, [name]: accountId }))
              }
            />
          )}
          <div className="flex flex-wrap items-center justify-between gap-2">
            <span className="text-sm text-muted-foreground">
              {showAll
                ? "Every row in the file."
                : flagged.length
                  ? "Rows with problems, and rows categorized differently than usual."
                  : "Nothing needs a look."}
            </span>
            <Button
              variant="ghost"
              size="sm"
              onClick={() => {
                setShowAll(!showAll)
                setShown(PAGE)
              }}
            >
              {showAll ? "Show rows that need a look" : "Show every row"}
            </Button>
          </div>
          {listed.length > 0 && (
            <ImportTable
              rows={listed.slice(0, shown)}
              choices={{
                categories,
                unknownAccounts: preview.unknownAccounts,
                leftOut,
                unflagged,
                keepPossible,
                onCategory: (line, categoryId) =>
                  setOverrides((current) => ({
                    ...current,
                    [line]: categoryId,
                  })),
                onLeaveOut: (line, on) =>
                  setLeftOut((current) => toggled(current, line, on)),
                onRecurring: (line, on) =>
                  setUnflagged((current) => toggled(current, line, !on)),
                onKeepPossible: (line, on) =>
                  setKeepPossible((current) => toggled(current, line, on)),
              }}
            />
          )}
          {listed.length > shown && (
            <div className="flex flex-wrap items-center gap-3">
              <span className="text-sm text-muted-foreground">
                Showing {shown.toLocaleString()} of{" "}
                {listed.length.toLocaleString()} rows.
              </span>
              <Button
                variant="outline"
                size="sm"
                onClick={() => setShown((n) => n + PAGE)}
              >
                Show {Math.min(PAGE, listed.length - shown).toLocaleString()}{" "}
                more
              </Button>
            </div>
          )}
          <Button
            className="self-start"
            variant={
              problems.length > 0 || ready.length === 0 ? "outline" : "default"
            }
            disabled={pending || problems.length > 0 || ready.length === 0}
            onClick={importRows}
          >
            {importLabel(summary)}
          </Button>
        </>
      )}
    </div>
  )
}
