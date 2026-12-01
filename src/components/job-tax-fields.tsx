import { useId } from "react"

import { MoneyInput } from "@/components/form-fields"
import {
  dollars,
  taxSummary,
  w4Adjusted,
  w4Summary,
  type JobDraft,
  type TaxDraft,
} from "@/components/job-draft"
import { FoldSection, type JobSectionProps } from "@/components/job-form-parts"
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
} from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select"
import { Switch } from "@/components/ui/switch"
import { oneOf } from "@/lib/form"
import { FILING_STATUSES } from "@/lib/paycheck/tax-years"

type W4Amount = "dependents" | "otherIncome" | "w4Deductions" | "extra"

const W4_AMOUNTS: { key: W4Amount; id: string; name: string; label: string }[] =
  [
    {
      key: "dependents",
      id: "dependents",
      name: "w4.dependentsAmount",
      label: "Step 3: dependents (yearly $)",
    },
    {
      key: "otherIncome",
      id: "4a",
      name: "w4.otherIncome",
      label: "Step 4(a): other income (yearly $)",
    },
    {
      key: "w4Deductions",
      id: "4b",
      name: "w4.deductions",
      label: "Step 4(b): deductions (yearly $)",
    },
    {
      key: "extra",
      id: "4c",
      name: "w4.extraWithholding",
      label: "Step 4(c): extra withholding ($ a check)",
    },
  ]

function TaxFields({
  label,
  name,
  value,
  onChange,
}: {
  label: string
  name: string
  value: TaxDraft
  onChange: (tax: TaxDraft) => void
}) {
  const id = useId()
  return (
    <Field>
      <FieldLabel htmlFor={id}>{label}</FieldLabel>
      <div className="grid items-end gap-2 sm:grid-cols-[10rem_1fr_1fr]">
        <NativeSelect
          id={id}
          className="w-full"
          value={value.mode}
          onChange={(event) =>
            onChange({
              ...value,
              mode: oneOf(
                ["none", "percent", "amount"],
                event.target.value,
                value.mode
              ),
            })
          }
        >
          <NativeSelectOption value="none">None</NativeSelectOption>
          <NativeSelectOption value="percent">
            % of taxable pay
          </NativeSelectOption>
          <NativeSelectOption value="amount">$ a check</NativeSelectOption>
        </NativeSelect>
        {value.mode !== "none" && (
          <>
            <Field>
              <FieldLabel htmlFor={`${id}-value`} className="text-sm">
                {value.mode === "percent" ? "Rate (%)" : "Amount ($)"}
              </FieldLabel>
              <Input
                id={`${id}-value`}
                name={`${name}.value`}
                inputMode="decimal"
                placeholder={value.mode === "percent" ? "4.7" : "0.00"}
                value={value.value}
                onChange={(event) =>
                  onChange({ ...value, value: event.target.value })
                }
              />
            </Field>
            <Field>
              <FieldLabel htmlFor={`${id}-bonus`} className="text-sm">
                On bonuses (%, optional)
              </FieldLabel>
              <Input
                id={`${id}-bonus`}
                inputMode="decimal"
                placeholder="Same rate"
                value={value.bonusPercent}
                onChange={(event) =>
                  onChange({ ...value, bonusPercent: event.target.value })
                }
              />
            </Field>
          </>
        )}
      </div>
    </Field>
  )
}

export function W4Fields({
  ids,
  draft,
  onChange,
  isNew,
}: JobSectionProps & { isNew: boolean }) {
  return (
    <FoldSection
      title="Form W-4"
      summary={w4Summary(draft)}
      defaultOpen={w4Adjusted(draft) || isNew}
    >
      <FieldDescription>
        The filing status is required. Fill in the other steps only if your W-4
        does; a blank amount counts as zero.
      </FieldDescription>
      <div className="grid gap-4 sm:grid-cols-2">
        <Field>
          <FieldLabel htmlFor={`${ids}-filing`}>
            Step 1(c): filing status
          </FieldLabel>
          <NativeSelect
            id={`${ids}-filing`}
            className="w-full"
            name="w4.filingStatus"
            value={draft.filingStatus}
            onChange={(e) =>
              onChange({
                filingStatus: oneOf(
                  FILING_STATUSES,
                  e.target.value,
                  draft.filingStatus || "single"
                ),
              })
            }
          >
            <NativeSelectOption value="" disabled>
              Choose from your W-4
            </NativeSelectOption>
            <NativeSelectOption value="married_jointly">
              Married filing jointly
            </NativeSelectOption>
            <NativeSelectOption value="single">
              Single or married filing separately
            </NativeSelectOption>
            <NativeSelectOption value="head_of_household">
              Head of household
            </NativeSelectOption>
          </NativeSelect>
        </Field>
        <Field orientation="horizontal" className="self-end">
          <Switch
            id={`${ids}-step2`}
            aria-labelledby={`${ids}-step2-label`}
            checked={draft.multipleJobs}
            onCheckedChange={(multipleJobs) => onChange({ multipleJobs })}
          />
          <FieldContent>
            <FieldLabel htmlFor={`${ids}-step2`} id={`${ids}-step2-label`}>
              Step 2 box checked
            </FieldLabel>
          </FieldContent>
        </Field>
        {W4_AMOUNTS.map((amount) => (
          <Field key={amount.key}>
            <FieldLabel htmlFor={`${ids}-${amount.id}`}>
              {amount.label}
            </FieldLabel>
            <MoneyInput
              id={`${ids}-${amount.id}`}
              name={amount.name}
              onBlur={(e) =>
                onChange({ [amount.key]: dollars(e.target.value) })
              }
              value={draft[amount.key]}
              onChange={(e) => onChange({ [amount.key]: e.target.value })}
            />
          </Field>
        ))}
      </div>
    </FoldSection>
  )
}

export function LocalTaxFields({
  draft,
  onChange,
}: {
  draft: JobDraft
  onChange: (patch: Partial<JobDraft>) => void
}) {
  return (
    <FoldSection
      title="State and local tax"
      summary={taxSummary(draft)}
      defaultOpen={
        draft.stateTax.mode !== "none" || draft.localTax.mode !== "none"
      }
    >
      <FieldDescription>
        Your paystub's rate, applied to pay after pre-tax deductions. A bonus %
        is optional.
      </FieldDescription>
      <TaxFields
        label="State"
        name="stateTax"
        value={draft.stateTax}
        onChange={(stateTax) => onChange({ stateTax })}
      />
      <TaxFields
        label="Local"
        name="localTax"
        value={draft.localTax}
        onChange={(localTax) => onChange({ localTax })}
      />
    </FoldSection>
  )
}
