import { IconPlus, IconX } from "@tabler/icons-react"
import { cn } from "cn"

import {
  newBonus,
  quarterOptions,
  type BonusRow,
} from "@/components/card-terms"
import { Button } from "@/components/ui/button"
import { Field, FieldDescription, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { NativeSelect, NativeSelectOption } from "@/components/ui/native-select"
import { CAP_PERIODS, type RewardsCurrency } from "@/lib/cards"
import { today } from "@/lib/dates"
import { oneOf } from "@/lib/form"
import type { RewardCategory } from "@/server/cards"

function Labeled({
  label,
  className,
  children,
}: {
  label: string
  className?: string
  children: React.ReactNode
}) {
  return (
    <label className={cn("grid gap-1.5 text-sm font-medium", className)}>
      {label}
      {children}
    </label>
  )
}

function BonusFields({
  row,
  index,
  currency,
  rewardCategories,
  quarters,
  onChange,
  onRemove,
}: {
  row: BonusRow
  index: number
  currency: RewardsCurrency
  rewardCategories: RewardCategory[]
  quarters: { value: string; label: string }[]
  onChange: (change: Partial<BonusRow>) => void
  onRemove: () => void
}) {
  return (
    <div className="grid gap-2 rounded-lg border p-3 sm:grid-cols-[1fr_5rem_auto]">
      <Labeled label="Category">
        <NativeSelect
          aria-label="Category"
          name={`bonuses.${index}.rewardCategoryId`}
          className="w-full"
          value={row.rewardCategoryId}
          onChange={(event) =>
            onChange({ rewardCategoryId: event.target.value })
          }
        >
          <NativeSelectOption value="">Choose a category</NativeSelectOption>
          {rewardCategories.map((category) => (
            <NativeSelectOption key={category.id} value={category.id}>
              {category.name}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      </Labeled>
      <Labeled label="Rate">
        <Input
          aria-label="Rate"
          name={`bonuses.${index}.rate`}
          inputMode="decimal"
          placeholder={currency === "cash" ? "3" : "2"}
          value={row.rate}
          onChange={(event) => onChange({ rate: event.target.value })}
        />
      </Labeled>
      <Button
        type="button"
        variant="ghost"
        size="icon"
        className="self-end"
        aria-label="Remove bonus"
        onClick={onRemove}
      >
        <IconX />
      </Button>
      <div className="grid gap-2 sm:col-span-3 sm:grid-cols-3">
        <Labeled label="Cap ($)">
          <Input
            aria-label="Spending cap"
            name={`bonuses.${index}.cap`}
            inputMode="decimal"
            placeholder="No cap"
            value={row.cap}
            onChange={(event) => onChange({ cap: event.target.value })}
          />
        </Labeled>
        <Labeled label="Per">
          <NativeSelect
            aria-label="Cap period"
            className="w-full"
            value={row.capPeriod}
            onChange={(event) =>
              onChange({
                capPeriod: oneOf(CAP_PERIODS, event.target.value, "month"),
              })
            }
          >
            {CAP_PERIODS.map((period) => (
              <NativeSelectOption key={period} value={period}>
                a {period}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </Labeled>
        <Labeled label="When">
          <NativeSelect
            aria-label="When"
            className="w-full"
            value={row.when}
            onChange={(event) => onChange({ when: event.target.value })}
          >
            <NativeSelectOption value="">Always</NativeSelectOption>
            {quarters.map((option) => (
              <NativeSelectOption key={option.value} value={option.value}>
                {option.label}
              </NativeSelectOption>
            ))}
          </NativeSelect>
        </Labeled>
        <Labeled label="Condition (optional)" className="sm:col-span-3">
          <Input
            aria-label="Condition"
            placeholder="e.g. booked on the card's site"
            value={row.condition}
            onChange={(event) => onChange({ condition: event.target.value })}
          />
        </Labeled>
      </div>
    </div>
  )
}

export function BonusCategories({
  bonuses,
  currency,
  rewardCategories,
  onChange,
}: {
  bonuses: BonusRow[]
  currency: RewardsCurrency
  rewardCategories: RewardCategory[]
  onChange: (bonuses: BonusRow[]) => void
}) {
  const quarters = quarterOptions(bonuses, today())
  return (
    <Field>
      <FieldLabel>Bonus categories</FieldLabel>
      <FieldDescription>
        {currency === "cash"
          ? "Cash back as a percentage, like 3 for 3%."
          : `${currency === "points" ? "Points" : "Miles"} per dollar, like 2 for 2x.`}{" "}
        Pick a quarter for rotating categories.
      </FieldDescription>
      <div className="flex flex-col gap-3">
        {bonuses.map((row, index) => (
          <BonusFields
            key={row.key}
            row={row}
            index={index}
            currency={currency}
            rewardCategories={rewardCategories}
            quarters={quarters}
            onChange={(change) =>
              onChange(
                bonuses.map((r) =>
                  r.key === row.key ? { ...r, ...change } : r
                )
              )
            }
            onRemove={() => onChange(bonuses.filter((r) => r.key !== row.key))}
          />
        ))}
        <Button
          type="button"
          variant="ghost"
          className="self-start"
          onClick={() => onChange([...bonuses, newBonus()])}
        >
          <IconPlus />
          Add bonus category
        </Button>
      </div>
    </Field>
  )
}
