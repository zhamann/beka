import { AmountRuleInput } from "@/components/amount-rule-input"
import { MoneyInput } from "@/components/form-fields"
import { dollars } from "@/components/job-draft"
import { FoldSection, type JobSectionProps } from "@/components/job-form-parts"
import {
  BUSINESS_DAY_RULES,
  ScheduleFields,
} from "@/components/schedule-fields"
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select"
import { Switch } from "@/components/ui/switch"
import { oneOf } from "@/lib/form"

function HourlyFields({ ids, draft, onChange }: JobSectionProps) {
  return (
    <>
      <Field>
        <FieldLabel htmlFor={`${ids}-rate`}>Hourly rate</FieldLabel>
        <MoneyInput
          id={`${ids}-rate`}
          name="pay.rate"
          onBlur={(e) => onChange({ rate: dollars(e.target.value) })}
          value={draft.rate}
          onChange={(e) => onChange({ rate: e.target.value })}
        />
      </Field>
      <Field>
        <FieldLabel htmlFor={`${ids}-hours`}>Hours a paycheck</FieldLabel>
        <Input
          id={`${ids}-hours`}
          name="pay.hoursPerPeriod"
          inputMode="decimal"
          value={draft.hours}
          onChange={(e) => onChange({ hours: e.target.value })}
        />
      </Field>
      <Field>
        <FieldLabel htmlFor={`${ids}-ot`}>Overtime hours</FieldLabel>
        <Input
          id={`${ids}-ot`}
          name="pay.overtimeHours"
          inputMode="decimal"
          value={draft.overtime}
          onChange={(e) => onChange({ overtime: e.target.value })}
        />
      </Field>
    </>
  )
}

export function PayFields({ ids, draft, onChange }: JobSectionProps) {
  return (
    <FieldSet>
      <FieldLegend>Pay</FieldLegend>
      <div className="grid gap-4 sm:grid-cols-4">
        <Field>
          <FieldLabel htmlFor={`${ids}-type`}>Pay type</FieldLabel>
          <NativeSelect
            id={`${ids}-type`}
            className="w-full"
            value={draft.payType}
            onChange={(e) =>
              onChange({
                payType: oneOf(
                  ["salary", "hourly"],
                  e.target.value,
                  draft.payType
                ),
              })
            }
          >
            <NativeSelectOption value="salary">Salary</NativeSelectOption>
            <NativeSelectOption value="hourly">Hourly</NativeSelectOption>
          </NativeSelect>
        </Field>
        {draft.payType === "salary" ? (
          <Field className="sm:col-span-3">
            <FieldLabel htmlFor={`${ids}-annual`}>Yearly salary</FieldLabel>
            <MoneyInput
              id={`${ids}-annual`}
              name="pay.annual"
              onBlur={(e) => onChange({ annual: dollars(e.target.value) })}
              value={draft.annual}
              onChange={(e) => onChange({ annual: e.target.value })}
            />
          </Field>
        ) : (
          <HourlyFields ids={ids} draft={draft} onChange={onChange} />
        )}
      </div>
      <ScheduleFields
        label="How often"
        value={draft.schedule}
        onChange={(schedule) => onChange({ schedule })}
        kinds={["weekly", "biweekly", "semimonthly", "monthly"]}
      />
      <Field>
        <FieldLabel htmlFor={`${ids}-rule`}>
          Paydays on weekends and bank holidays
        </FieldLabel>
        <NativeSelect
          id={`${ids}-rule`}
          className="w-full"
          value={draft.rule}
          onChange={(e) =>
            onChange({
              rule: oneOf(
                BUSINESS_DAY_RULES.map((option) => option.value),
                e.target.value,
                draft.rule
              ),
            })
          }
        >
          {BUSINESS_DAY_RULES.map((option) => (
            <NativeSelectOption key={option.value} value={option.value}>
              {option.label}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      </Field>
    </FieldSet>
  )
}

export function BonusFields({ ids, draft, onChange }: JobSectionProps) {
  return (
    <FoldSection
      title="Bonus"
      summary={draft.hasBonus ? "Pays a regular bonus" : "No bonus"}
      defaultOpen={draft.hasBonus}
    >
      <Field orientation="horizontal">
        <Switch
          id={`${ids}-has-bonus`}
          aria-labelledby={`${ids}-has-bonus-label`}
          checked={draft.hasBonus}
          onCheckedChange={(hasBonus) => onChange({ hasBonus })}
        />
        <FieldLabel htmlFor={`${ids}-has-bonus`} id={`${ids}-has-bonus-label`}>
          This job pays a regular bonus
        </FieldLabel>
      </Field>
      {draft.hasBonus && (
        <>
          <AmountRuleInput
            label="Bonus each payout"
            name="bonus.value"
            percentLabel="% of salary"
            value={draft.bonus}
            onChange={(bonus) => onChange({ bonus })}
          />
          <ScheduleFields
            label="How often"
            value={draft.bonusSchedule}
            onChange={(bonusSchedule) => onChange({ bonusSchedule })}
            kinds={["monthly", "quarterly", "yearly"]}
          />
          <Field orientation="horizontal">
            <Switch
              id={`${ids}-with-paycheck`}
              aria-labelledby={`${ids}-with-paycheck-label`}
              checked={draft.bonusWithPaycheck}
              onCheckedChange={(bonusWithPaycheck) =>
                onChange({ bonusWithPaycheck })
              }
            />
            <FieldContent>
              <FieldLabel
                htmlFor={`${ids}-with-paycheck`}
                id={`${ids}-with-paycheck-label`}
              >
                Added to that day's paycheck
              </FieldLabel>
              <FieldDescription>
                Otherwise it arrives as its own deposit.
              </FieldDescription>
            </FieldContent>
          </Field>
        </>
      )}
    </FoldSection>
  )
}
