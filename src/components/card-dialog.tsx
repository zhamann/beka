import { actions } from "astro:actions"
import { useId, useState, type ReactElement } from "react"

import {
  AccountFields,
  NotesField,
  readAccountFields,
} from "@/components/account-fields"
import { BalanceFields, readBalance } from "@/components/balance-fields"
import { BonusCategories } from "@/components/card-bonus-fields"
import { FeeFields } from "@/components/card-fee-fields"
import {
  bonusRows,
  bonusTerms,
  creditRows,
  creditTerms,
  toNumber,
} from "@/components/card-terms"
import {
  FormDialog,
  resetOnClose,
  type Closable,
} from "@/components/form-dialog"
import { SelectField, TextField } from "@/components/form-fields"
import {
  Field,
  FieldContent,
  FieldDescription,
  FieldLabel,
  FieldLegend,
  FieldSet,
} from "@/components/ui/field"
import { Switch } from "@/components/ui/switch"
import {
  REWARDS_CURRENCIES,
  REWARDS_CURRENCY_LABELS,
  type RewardsCurrency,
} from "@/lib/cards"
import { optionalNumber, oneOf } from "@/lib/form"
import { centsToInput } from "@/lib/money"
import type { Card, RewardCategory } from "@/server/cards"
import type { Member } from "@/server/household"

function CardDialogForm({
  card,
  members,
  rewardCategories,
  trigger,
  onClosed,
}: {
  card?: Card
  members: Member[]
  rewardCategories: RewardCategory[]
  trigger: ReactElement
} & Closable) {
  const ids = useId()
  const [currency, setCurrency] = useState<RewardsCurrency>(
    card?.rewardsCurrency ?? "cash"
  )
  const [foreignFee, setForeignFee] = useState(
    card?.foreignTransactionFee ?? false
  )
  const [carriesBalance, setCarriesBalance] = useState(
    card?.carriesBalance ?? false
  )
  const [annualFee, setAnnualFee] = useState(
    centsToInput(card?.annualFee || null)
  )
  const [bonuses, setBonuses] = useState(() => bonusRows(card))
  const [credits, setCredits] = useState(() => creditRows(card))

  return (
    <FormDialog
      onClosed={onClosed}
      wide
      title={card ? `Edit ${card.name}` : "Add a credit card"}
      description="Its rewards decide which card Beka suggests where."
      trigger={trigger}
      submitLabel={card ? "Save" : "Add card"}
      onSubmit={(form) => {
        const input = readAccountFields(form)
        const terms = {
          rewardsCurrency: currency,
          pointValue:
            currency === "cash"
              ? 1
              : (optionalNumber(form, "pointValue") ?? NaN),
          baseRate: optionalNumber(form, "baseRate") ?? NaN,
          annualFee: toNumber(annualFee) ?? 0,
          annualFeeMonth: optionalNumber(form, "annualFeeMonth"),
          foreignTransactionFee: foreignFee,
          creditLimit: optionalNumber(form, "creditLimit"),
          apr: optionalNumber(form, "apr"),
          statementDueDay: optionalNumber(form, "statementDueDay"),
          carriesBalance,
          bonuses: bonusTerms(bonuses),
          credits: creditTerms(credits),
        }
        return card
          ? actions.updateCard({ id: card.id, ...input, terms })
          : actions.createCard({ ...input, terms, balance: readBalance(form) })
      }}
    >
      <AccountFields
        account={card}
        kinds={["credit_card"]}
        members={members}
        namePlaceholder="e.g. Travel card"
      />
      <FieldSet>
        <FieldLegend>Rewards</FieldLegend>
        <div className="grid items-start gap-4 sm:grid-cols-3">
          <SelectField
            name="rewardsCurrency"
            label="Earns"
            value={currency}
            onChange={(event) =>
              setCurrency(
                oneOf(REWARDS_CURRENCIES, event.target.value, currency)
              )
            }
            options={REWARDS_CURRENCIES.map((value) => ({
              value,
              label: REWARDS_CURRENCY_LABELS[value],
            }))}
          />
          {currency !== "cash" && (
            <TextField
              name="pointValue"
              label={`Cents per ${currency === "points" ? "point" : "mile"}`}
              inputMode="decimal"
              placeholder="e.g. 1.25"
              defaultValue={
                card && card.rewardsCurrency !== "cash" ? card.pointValue : ""
              }
            />
          )}
          <TextField
            name="baseRate"
            label={
              currency === "cash"
                ? "Base cash back (%)"
                : `Base ${currency} per $1`
            }
            inputMode="decimal"
            placeholder="e.g. 1"
            defaultValue={card?.baseRate ?? ""}
            required
          />
          <p className="text-sm text-muted-foreground sm:col-span-3">
            The base rate is what the card earns on everything without a bonus.
          </p>
        </div>
        <BonusCategories
          bonuses={bonuses}
          currency={currency}
          rewardCategories={rewardCategories}
          onChange={setBonuses}
        />
      </FieldSet>
      <FeeFields
        annualFee={annualFee}
        annualFeeMonth={card?.annualFeeMonth}
        foreignFee={foreignFee}
        credits={credits}
        onAnnualFee={setAnnualFee}
        onForeignFee={setForeignFee}
        onCredits={setCredits}
      />
      <FieldSet>
        <FieldLegend>Account</FieldLegend>
        <div className="grid gap-4 sm:grid-cols-3">
          <TextField
            name="creditLimit"
            money
            label="Credit limit (optional)"
            inputMode="decimal"
            defaultValue={centsToInput(card?.creditLimit)}
          />
          <TextField
            name="apr"
            label="APR (%, optional)"
            inputMode="decimal"
            defaultValue={
              card?.apr === null || card?.apr === undefined
                ? ""
                : +(card.apr * 100).toFixed(4)
            }
          />
          <TextField
            name="statementDueDay"
            label="Payment due day (optional)"
            inputMode="numeric"
            defaultValue={card?.statementDueDay ?? ""}
          />
        </div>
        <Field orientation="horizontal">
          <Switch
            id={`${ids}-carries`}
            aria-labelledby={`${ids}-carries-label`}
            checked={carriesBalance}
            onCheckedChange={setCarriesBalance}
          />
          <FieldContent>
            <FieldLabel htmlFor={`${ids}-carries`} id={`${ids}-carries-label`}>
              Carries a balance month to month
            </FieldLabel>
            <FieldDescription>
              Ranks the card with your loans at its APR.
            </FieldDescription>
          </FieldContent>
        </Field>
        {!card && (
          <BalanceFields
            label="Current balance"
            description="Optional. You can update it any time."
            required={false}
          />
        )}
      </FieldSet>
      <NotesField account={card} />
    </FormDialog>
  )
}

export const CardDialog = resetOnClose(CardDialogForm)
