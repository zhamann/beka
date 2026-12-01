import { AmountRuleInput } from "@/components/amount-rule-input"
import {
  deductionSummary,
  newContribution,
  newDeduction,
  removeRow,
  retypeContribution,
  retypeDeduction,
  updateRow,
  type ContributionDraft,
  type DeductionDraft,
} from "@/components/job-draft"
import {
  FoldSection,
  RemoveButton,
  RowButton,
  type JobSectionProps,
} from "@/components/job-form-parts"
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select"
import { Switch } from "@/components/ui/switch"
import { oneOf } from "@/lib/form"
import {
  DEDUCTION_TYPE_KEYS,
  DEDUCTION_TYPES,
  EMPLOYER_CONTRIBUTION_TYPE_KEYS,
  EMPLOYER_CONTRIBUTION_TYPES,
  TAX_TREATMENTS,
} from "@/lib/paycheck/paycheck"

function DeductionRow({
  ids,
  index,
  deduction: d,
  hasBonus,
  onChange,
  onRemove,
}: {
  ids: string
  index: number
  deduction: DeductionDraft
  hasBonus: boolean
  onChange: (change: Partial<DeductionDraft>) => void
  onRemove: () => void
}) {
  return (
    <div className="grid gap-2 rounded-lg border p-3">
      <div className="grid grid-cols-[1fr_auto] gap-2 sm:grid-cols-[1fr_1fr_auto]">
        <NativeSelect
          aria-label="Type"
          className="w-full"
          value={d.type}
          onChange={(e) =>
            onChange(
              retypeDeduction(
                d,
                oneOf(DEDUCTION_TYPE_KEYS, e.target.value, d.type)
              )
            )
          }
        >
          {DEDUCTION_TYPE_KEYS.map((type) => (
            <NativeSelectOption key={type} value={type}>
              {DEDUCTION_TYPES[type].label}
            </NativeSelectOption>
          ))}
        </NativeSelect>
        <Input
          aria-label="Name"
          className="col-span-2 row-start-2 sm:col-span-1 sm:row-start-auto"
          placeholder="Name on your paystub"
          name={`deductions.${index}.name`}
          value={d.name}
          onChange={(e) => onChange({ name: e.target.value })}
        />
        <RemoveButton label="Remove deduction" onClick={onRemove} />
      </div>
      <AmountRuleInput
        label="Amount"
        name={`deductions.${index}.value`}
        value={d}
        onChange={onChange}
      />
      <div className="flex flex-wrap gap-x-6 gap-y-2">
        {d.type === "other" && (
          <NativeSelect
            aria-label="Taxed"
            value={d.treatment}
            onChange={(e) =>
              onChange({
                treatment: oneOf(TAX_TREATMENTS, e.target.value, d.treatment),
              })
            }
          >
            <NativeSelectOption value="pretax_income">
              Before income tax
            </NativeSelectOption>
            <NativeSelectOption value="pretax_all">
              Before income and payroll tax
            </NativeSelectOption>
            <NativeSelectOption value="posttax">After taxes</NativeSelectOption>
          </NativeSelect>
        )}
        {d.type === "hsa" && (
          <NativeSelect
            aria-label="HSA coverage"
            value={d.hsaCoverage}
            onChange={(e) =>
              onChange({
                hsaCoverage: oneOf(
                  ["self", "family"],
                  e.target.value,
                  d.hsaCoverage
                ),
              })
            }
          >
            <NativeSelectOption value="self">
              Self-only coverage
            </NativeSelectOption>
            <NativeSelectOption value="family">
              Family coverage
            </NativeSelectOption>
          </NativeSelect>
        )}
        {d.mode === "percent" && hasBonus && (
          <Field orientation="horizontal" className="w-auto">
            <Switch
              id={`${ids}-bonus-${d.key}`}
              aria-labelledby={`${ids}-bonus-${d.key}-label`}
              checked={d.appliesToBonus}
              onCheckedChange={(appliesToBonus) => onChange({ appliesToBonus })}
            />
            <FieldLabel
              htmlFor={`${ids}-bonus-${d.key}`}
              id={`${ids}-bonus-${d.key}-label`}
            >
              Also from bonuses
            </FieldLabel>
          </Field>
        )}
      </div>
    </div>
  )
}

function ContributionRow({
  index,
  contribution: c,
  onChange,
  onRemove,
}: {
  index: number
  contribution: ContributionDraft
  onChange: (change: Partial<ContributionDraft>) => void
  onRemove: () => void
}) {
  return (
    <div className="grid grid-cols-[1fr_auto] gap-2 rounded-lg border p-3 sm:grid-cols-[1fr_1fr_auto]">
      <NativeSelect
        aria-label="Type"
        className="w-full"
        value={c.type}
        onChange={(e) =>
          onChange(
            retypeContribution(
              c,
              oneOf(EMPLOYER_CONTRIBUTION_TYPE_KEYS, e.target.value, c.type)
            )
          )
        }
      >
        {EMPLOYER_CONTRIBUTION_TYPE_KEYS.map((type) => (
          <NativeSelectOption key={type} value={type}>
            {EMPLOYER_CONTRIBUTION_TYPES[type]}
          </NativeSelectOption>
        ))}
      </NativeSelect>
      <Input
        aria-label="Name"
        className="col-span-2 row-start-2 sm:col-span-1 sm:row-start-auto"
        value={c.name}
        onChange={(e) => onChange({ name: e.target.value })}
      />
      <RemoveButton label="Remove contribution" onClick={onRemove} />
      <div className="col-span-2 sm:col-span-3">
        <AmountRuleInput
          label="Amount"
          name={`employerContributions.${index}.value`}
          value={c}
          onChange={onChange}
        />
      </div>
    </div>
  )
}

export function DeductionFields({ ids, draft, onChange }: JobSectionProps) {
  const { deductions, contributions } = draft
  return (
    <FoldSection
      title="Deductions"
      summary={deductionSummary(draft)}
      defaultOpen={deductions.length + contributions.length > 0}
    >
      <FieldDescription>
        Retirement, HSA, insurance premiums, and anything else taken out of each
        check.
      </FieldDescription>
      {deductions.map((d, index) => (
        <DeductionRow
          key={d.key}
          ids={ids}
          index={index}
          deduction={d}
          hasBonus={draft.hasBonus}
          onChange={(change) =>
            onChange({ deductions: updateRow(deductions, d.key, change) })
          }
          onRemove={() =>
            onChange({ deductions: removeRow(deductions, d.key) })
          }
        />
      ))}
      <RowButton
        label="Add deduction"
        onClick={() =>
          onChange({ deductions: [...deductions, newDeduction()] })
        }
      />
      <Field>
        <FieldLabel>Employer contributions</FieldLabel>
        <FieldDescription>
          Money your employer adds, like a 401(k) match. It isn't part of the
          deposit.
        </FieldDescription>
        {contributions.map((c, index) => (
          <ContributionRow
            key={c.key}
            index={index}
            contribution={c}
            onChange={(change) =>
              onChange({
                contributions: updateRow(contributions, c.key, change),
              })
            }
            onRemove={() =>
              onChange({ contributions: removeRow(contributions, c.key) })
            }
          />
        ))}
        <RowButton
          label="Add employer contribution"
          onClick={() =>
            onChange({ contributions: [...contributions, newContribution()] })
          }
        />
      </Field>
    </FoldSection>
  )
}
