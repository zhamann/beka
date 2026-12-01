import { IconPlus } from "@tabler/icons-react"

import { NEW_KINDS } from "@/components/import-review"
import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import {
  NativeSelect,
  NativeSelectOptGroup,
  NativeSelectOption,
} from "@/components/ui/native-select"
import { ACCOUNT_KIND_LABELS, type AccountKind } from "@/lib/accounts"
import { oneOf } from "@/lib/form"

export function UnknownCategories({
  names,
  pending,
  onCreate,
}: {
  names: string[]
  pending: boolean
  onCreate: (name: string) => void
}) {
  return (
    <Alert>
      <AlertTitle>Unknown categories</AlertTitle>
      <AlertDescription className="flex flex-col gap-2">
        <span>
          Create them as Spending categories, or pick an existing category for
          each row below.
        </span>
        <div className="flex flex-wrap gap-2">
          {names.map((name) => (
            <Button
              key={name}
              size="sm"
              variant="outline"
              disabled={pending}
              onClick={() => onCreate(name)}
            >
              <IconPlus />
              {name}
            </Button>
          ))}
        </div>
      </AlertDescription>
    </Alert>
  )
}

export function UnknownAccounts({
  names,
  accounts,
  accountFor,
  pending,
  onChoose,
  onCreate,
}: {
  names: string[]
  accounts: { id: number; name: string }[]
  accountFor: Record<string, number>
  pending: boolean
  onChoose: (name: string, accountId: number) => void
  onCreate: (name: string, kind: AccountKind) => void
}) {
  return (
    <Alert>
      <AlertTitle id="unknown-accounts">Unknown accounts</AlertTitle>
      <AlertDescription className="flex flex-col gap-3">
        <span>
          Pick the account each name means, or add it as a new one here. A new
          card or loan goes on the <a href="/cards">Cards</a> or{" "}
          <a href="/loans">Loans</a> page. This upload and your fixes are kept,
          so come back here and pick the new account.
        </span>
        {names.map((name) => (
          <div
            key={name}
            className="grid gap-2 @xl:grid-cols-[minmax(0,12rem)_1fr] @xl:items-center"
          >
            <span className="font-medium text-foreground">“{name}”</span>
            <NativeSelect
              aria-label={`Account for “${name}”`}
              className="w-full"
              value={accountFor[name] ?? ""}
              disabled={pending}
              onChange={(event) => {
                const choice = event.target.value
                if (choice.startsWith("new:"))
                  onCreate(name, oneOf(NEW_KINDS, choice.slice(4), "checking"))
                else onChoose(name, Number(choice))
              }}
            >
              <NativeSelectOption value="">
                Choose an account
              </NativeSelectOption>
              <NativeSelectOptGroup label="Your accounts">
                {accounts.map((account) => (
                  <NativeSelectOption key={account.id} value={account.id}>
                    {account.name}
                  </NativeSelectOption>
                ))}
              </NativeSelectOptGroup>
              <NativeSelectOptGroup label={`Add “${name}” as a new`}>
                {NEW_KINDS.map((kind) => (
                  <NativeSelectOption key={kind} value={`new:${kind}`}>
                    {ACCOUNT_KIND_LABELS[kind]} account
                  </NativeSelectOption>
                ))}
              </NativeSelectOptGroup>
            </NativeSelect>
          </div>
        ))}
      </AlertDescription>
    </Alert>
  )
}
