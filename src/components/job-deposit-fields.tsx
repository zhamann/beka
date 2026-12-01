import { AmountRuleInput } from "@/components/amount-rule-input"
import { newSplit, removeRow, updateRow } from "@/components/job-draft"
import {
  RemoveButton,
  RowButton,
  type JobSectionProps,
} from "@/components/job-form-parts"
import {
  Field,
  FieldDescription,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/components/ui/field"
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select"
import type { Account } from "@/server/accounts"

export function DepositFields({
  ids,
  draft,
  onChange,
  accounts,
}: JobSectionProps & { accounts: Account[] }) {
  const { splits } = draft
  const accountOptions = accounts.map((account) => (
    <NativeSelectOption key={account.id} value={account.id}>
      {account.name}
    </NativeSelectOption>
  ))
  return (
    <FieldSet>
      <FieldLegend>Deposit</FieldLegend>
      <Field>
        <FieldLabel htmlFor={`${ids}-deposit`}>Main account</FieldLabel>
        <NativeSelect
          id={`${ids}-deposit`}
          className="w-full"
          value={draft.depositAccountId}
          onChange={(e) => onChange({ depositAccountId: e.target.value })}
        >
          <NativeSelectOption value="">Not set</NativeSelectOption>
          {accountOptions}
        </NativeSelect>
        <FieldDescription>
          Gets whatever isn't split off below.
        </FieldDescription>
      </Field>
      {splits.map((s, index) => (
        <div
          key={s.key}
          className="grid grid-cols-[1fr_auto] items-end gap-2 rounded-lg border p-3 sm:grid-cols-[1fr_1fr_auto]"
        >
          <div className="grid gap-1.5">
            <span id={`${ids}-split-${s.key}`} className="text-sm font-medium">
              Also deposit into
            </span>
            <NativeSelect
              aria-labelledby={`${ids}-split-${s.key}`}
              name={`splits.${index}.accountId`}
              className="w-full"
              value={s.accountId}
              onChange={(e) =>
                onChange({
                  splits: updateRow(splits, s.key, {
                    accountId: e.target.value,
                  }),
                })
              }
            >
              <NativeSelectOption value="">
                Choose an account
              </NativeSelectOption>
              {accountOptions}
            </NativeSelect>
          </div>
          <div className="col-span-2 row-start-2 sm:col-span-1 sm:row-start-auto">
            <AmountRuleInput
              label="Amount"
              name={`splits.${index}.value`}
              percentLabel="% of deposit"
              value={s}
              onChange={(next) =>
                onChange({ splits: updateRow(splits, s.key, next) })
              }
            />
          </div>
          <RemoveButton
            label="Remove split"
            onClick={() => onChange({ splits: removeRow(splits, s.key) })}
          />
        </div>
      ))}
      <RowButton
        label="Split to another account"
        onClick={() => onChange({ splits: [...splits, newSplit()] })}
      />
    </FieldSet>
  )
}
