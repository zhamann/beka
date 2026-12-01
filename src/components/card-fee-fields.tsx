import { IconPlus, IconX } from "@tabler/icons-react"
import { useId } from "react"

import {
  MONTHS,
  newCredit,
  toNumber,
  type CreditRow,
} from "@/components/card-terms"
import { MoneyInput, SelectField } from "@/components/form-fields"
import { Button } from "@/components/ui/button"
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { Switch } from "@/components/ui/switch"

function Credits({
  credits,
  onChange,
}: {
  credits: CreditRow[]
  onChange: (credits: CreditRow[]) => void
}) {
  const update = (key: number, change: Partial<CreditRow>) =>
    onChange(
      credits.map((row) => (row.key === key ? { ...row, ...change } : row))
    )
  return (
    <Field>
      <FieldLabel>Statement credits</FieldLabel>
      <FieldDescription>
        Yearly credits that offset the fee, like a dining credit.
      </FieldDescription>
      <div className="flex flex-col gap-2">
        {credits.map((row) => (
          <div key={row.key} className="grid grid-cols-[1fr_7rem_auto] gap-2">
            <Input
              aria-label="Credit name"
              placeholder="e.g. Dining credit"
              value={row.name}
              onChange={(event) =>
                update(row.key, { name: event.target.value })
              }
            />
            <MoneyInput
              aria-label="Yearly value"
              value={row.annualValue}
              onChange={(event) =>
                update(row.key, { annualValue: event.target.value })
              }
            />
            <Button
              type="button"
              variant="ghost"
              size="icon"
              aria-label="Remove credit"
              onClick={() => onChange(credits.filter((r) => r.key !== row.key))}
            >
              <IconX />
            </Button>
          </div>
        ))}
        <Button
          type="button"
          variant="ghost"
          className="self-start"
          onClick={() => onChange([...credits, newCredit()])}
        >
          <IconPlus />
          Add credit
        </Button>
      </div>
    </Field>
  )
}

export function FeeFields({
  annualFee,
  annualFeeMonth,
  foreignFee,
  credits,
  onAnnualFee,
  onForeignFee,
  onCredits,
}: {
  annualFee: string
  annualFeeMonth: number | null | undefined
  foreignFee: boolean
  credits: CreditRow[]
  onAnnualFee: (fee: string) => void
  onForeignFee: (charges: boolean) => void
  onCredits: (credits: CreditRow[]) => void
}) {
  const ids = useId()
  return (
    <FieldSet>
      <FieldLegend>Fees and credits</FieldLegend>
      <div className="grid gap-4 sm:grid-cols-2">
        <Field>
          <FieldLabel htmlFor={`${ids}-fee`}>Annual fee</FieldLabel>
          <MoneyInput
            id={`${ids}-fee`}
            value={annualFee}
            onChange={(event) => onAnnualFee(event.target.value)}
          />
        </Field>
        {(toNumber(annualFee) ?? 0) > 0 && (
          <SelectField
            name="annualFeeMonth"
            label="Charged in"
            defaultValue={annualFeeMonth ?? ""}
            options={[{ value: "", label: "Not sure" }, ...MONTHS]}
          />
        )}
      </div>
      <Field orientation="horizontal">
        <Switch
          id={`${ids}-foreign`}
          aria-labelledby={`${ids}-foreign-label`}
          checked={foreignFee}
          onCheckedChange={onForeignFee}
        />
        <FieldContent>
          <FieldLabel htmlFor={`${ids}-foreign`} id={`${ids}-foreign-label`}>
            Charges foreign transaction fees
          </FieldLabel>
        </FieldContent>
      </Field>
      <Credits credits={credits} onChange={onCredits} />
    </FieldSet>
  )
}
