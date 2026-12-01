import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { formatDate, today } from "@/lib/dates"
import type { Frequency } from "@/lib/recurring"

import { logChange } from "./activity"
import { transaction } from "./database"
import { BekaError, notFound } from "./errors"
import {
  getRecurring,
  linkRecurring,
  recurringRow,
  selectRecurring,
  type RecurringPayment,
  type RecurringStatus,
} from "./recurring"
import { median, suggestionCharges } from "./recurring-detection"

const markedTransaction = z.object({
  id: z.number(),
  merchant: z.string(),
  amount: z.number(),
  date: z.string(),
  recurringId: z.number().nullable(),
})

function setStatus(
  db: DatabaseSync,
  id: number,
  status: RecurringStatus,
  summary: (name: string) => string
) {
  return transaction(db, () => {
    const before = getRecurring(db, id)
    db.prepare("UPDATE recurring SET status = ? WHERE id = ?").run(status, id)
    if (status === "dismissed")
      db.prepare(
        "UPDATE transactions SET recurring_id = NULL WHERE recurring_id = ?"
      ).run(id)
    if (status === "active") linkRecurring(db)
    const after = getRecurring(db, id)
    logChange(db, {
      action: "update",
      entity: "recurring",
      entityId: id,
      summary: summary(after.name),
      before: { status: before.status },
      after: { status: after.status },
    })
    return after
  })
}

export function confirmRecurring(db: DatabaseSync, id: number) {
  const payment = getRecurring(db, id)
  if (payment.status !== "suggested")
    throw new BekaError("invalid", "That isn't a suggestion.")
  const found = suggestionCharges(db, payment).map((c) => c.amount)
  const amountMode =
    found.length &&
    (Math.max(...found) - Math.min(...found)) / median(found) > 0.1
      ? "average"
      : "latest"
  db.prepare("UPDATE recurring SET amount_mode = ? WHERE id = ?").run(
    amountMode,
    id
  )
  return setStatus(db, id, "active", (name) => `Confirmed ${name} as recurring`)
}

export function dismissRecurring(db: DatabaseSync, id: number) {
  return setStatus(
    db,
    id,
    "dismissed",
    (name) => `Marked ${name} as not recurring`
  )
}

export function restoreSuggestion(db: DatabaseSync, id: number) {
  return setStatus(
    db,
    id,
    "suggested",
    (name) => `Put ${name} back as a suggestion`
  )
}

export function endRecurring(db: DatabaseSync, id: number) {
  return setStatus(db, id, "ended", (name) => `Ended ${name}`)
}

export function restartRecurring(db: DatabaseSync, id: number) {
  return setStatus(db, id, "active", (name) => `Restarted ${name}`)
}

export function keepRecurring(db: DatabaseSync, id: number, on = today()) {
  return transaction(db, () => {
    db.prepare("UPDATE recurring SET checked_at = ? WHERE id = ?").run(on, id)
    const payment = getRecurring(db, id, on)
    logChange(db, {
      action: "update",
      entity: "recurring",
      entityId: id,
      summary: `Confirmed ${payment.name} is still recurring`,
      after: { checkedAt: on },
    })
    return payment
  })
}

export interface RecurringInput {
  name: string
  merchant: string
  frequency: Frequency
  amountMode: "latest" | "average"
  matchMode: "any" | "near"
  manualAmount: number | null
  anchorDate: string | null
  categoryId: number | null
  accountId: number | null
}

export function createRecurring(
  db: DatabaseSync,
  input: RecurringInput
): RecurringPayment {
  return transaction(db, () => {
    const id = Number(
      db
        .prepare(
          `INSERT INTO recurring (merchant, name, frequency, match_mode, reference_amount, amount_mode,
           manual_amount, anchor_date, category_id, account_id, status, created_at)
           VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, 'active', ?)`
        )
        .run(
          input.merchant.trim() || input.name.trim(),
          input.name.trim(),
          input.frequency,
          input.matchMode,
          input.manualAmount,
          input.amountMode,
          input.manualAmount,
          input.anchorDate,
          input.categoryId,
          input.accountId,
          new Date().toISOString()
        ).lastInsertRowid
    )
    linkRecurring(db)
    const payment = getRecurring(db, id)
    logChange(db, {
      action: "create",
      entity: "recurring",
      entityId: id,
      summary: `Added the recurring payment ${payment.name}`,
      after: input,
    })
    return payment
  })
}

export function updateRecurring(
  db: DatabaseSync,
  id: number,
  input: RecurringInput
): RecurringPayment {
  return transaction(db, () => {
    const before = getRecurring(db, id)
    if (before.cardId !== null) {
      throw new BekaError("invalid", "Change a card's annual fee on the card.")
    }
    db.prepare(
      `UPDATE recurring SET name = ?, merchant = ?, frequency = ?, amount_mode = ?, match_mode = ?,
       manual_amount = ?, anchor_date = ?, category_id = ?, account_id = ?,
       reference_amount = coalesce(reference_amount, ?) WHERE id = ?`
    ).run(
      input.name.trim(),
      input.merchant.trim() || input.name.trim(),
      input.frequency,
      input.amountMode,
      input.matchMode,
      input.manualAmount,
      input.anchorDate,
      input.categoryId,
      input.accountId,
      input.manualAmount,
      id
    )
    db.prepare(
      "UPDATE transactions SET recurring_id = NULL WHERE recurring_id = ?"
    ).run(id)
    linkRecurring(db)
    const after = getRecurring(db, id)
    logChange(db, {
      action: "update",
      entity: "recurring",
      entityId: id,
      summary: `Updated the recurring payment ${after.name}`,
      before: { ...before, charges: undefined },
      after: input,
    })
    return after
  })
}

export function deleteRecurring(db: DatabaseSync, id: number) {
  transaction(db, () => {
    const before = getRecurring(db, id)
    if (before.cardId !== null)
      throw new BekaError(
        "invalid",
        "Remove the annual fee on the card instead."
      )
    db.prepare("DELETE FROM recurring WHERE id = ?").run(id)
    logChange(db, {
      action: "delete",
      entity: "recurring",
      entityId: id,
      summary: `Deleted the recurring payment ${before.name}`,
      before: { ...before, charges: undefined },
    })
  })
}

export function setTransactionRecurring(
  db: DatabaseSync,
  transactionId: number,
  target: number | Frequency | null
) {
  return transaction(db, () => {
    const t = markedTransaction
      .optional()
      .parse(
        db
          .prepare(
            "SELECT id, merchant, amount, date, recurring_id AS recurringId FROM transactions WHERE id = ?"
          )
          .get(transactionId)
      )
    if (!t) throw notFound("transaction")
    let recurringId: number | null = null
    if (typeof target === "number") {
      recurringId = getRecurring(db, target).id
    } else if (target !== null) {
      recurringId = Number(
        db
          .prepare(
            `INSERT INTO recurring (merchant, name, frequency, match_mode, reference_amount, amount_mode, status, created_at)
             VALUES (?, ?, ?, 'near', ?, 'latest', 'active', ?)`
          )
          .run(
            t.merchant,
            t.merchant,
            target,
            Math.abs(t.amount),
            new Date().toISOString()
          ).lastInsertRowid
      )
    }
    db.prepare(
      "UPDATE transactions SET recurring_id = ?, not_recurring = ? WHERE id = ?"
    ).run(recurringId, recurringId === null ? 1 : 0, transactionId)
    if (typeof target === "string") linkRecurring(db)
    logChange(db, {
      action: "update",
      entity: "transaction",
      entityId: transactionId,
      summary:
        recurringId === null
          ? `Marked ${t.merchant} on ${formatDate(t.date)} as not recurring`
          : `Marked ${t.merchant} on ${formatDate(t.date)} as recurring`,
      before: { recurringId: t.recurringId },
      after: { recurringId },
    })
  })
}

export function syncCardFee(
  db: DatabaseSync,
  card: {
    id: number
    name: string
    annualFee: number
    annualFeeMonth: number | null
  },
  on = today()
) {
  const existing = recurringRow
    .optional()
    .parse(db.prepare(`${selectRecurring} WHERE card_id = ?`).get(card.id))
  if (card.annualFee <= 0) {
    if (existing)
      db.prepare("DELETE FROM recurring WHERE id = ?").run(existing.id)
    return
  }
  const year = Number(on.slice(0, 4))
  const anchor = card.annualFeeMonth
    ? `${year}-${String(card.annualFeeMonth).padStart(2, "0")}-01`
    : null
  if (existing) {
    db.prepare(
      "UPDATE recurring SET name = ?, manual_amount = ?, anchor_date = ? WHERE id = ?"
    ).run(`${card.name} annual fee`, card.annualFee, anchor, existing.id)
  } else {
    db.prepare(
      `INSERT INTO recurring (merchant, name, frequency, match_mode, amount_mode, manual_amount,
       anchor_date, account_id, card_id, status, created_at)
       VALUES (?, ?, 'yearly', 'near', 'latest', ?, ?, ?, ?, 'active', ?)`
    ).run(
      `${card.name} annual fee`,
      `${card.name} annual fee`,
      card.annualFee,
      anchor,
      card.id,
      card.id,
      new Date().toISOString()
    )
  }
  linkRecurring(db)
}
