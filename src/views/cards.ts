import { listRewardCategories } from "@/server/cards"
import { listMembers } from "@/server/household"
import type { DatabaseSync } from "node:sqlite"

import { today } from "@/lib/dates"

import { listCards, whichCard } from "@/server/cards"

const percent = (value: number) => `${+value.toFixed(2)}%`

const sentence = (notes: string[]) =>
  notes
    .filter(Boolean)
    .map((note, i) =>
      i === 0 ? note : note.charAt(0).toLowerCase() + note.slice(1)
    )
    .join(", ")

const scope = (notes: string[]) => {
  const only = notes.find((note) => /\bonly$/i.test(note))
  return only?.replace(/\s*only$/i, "")
}

const points = (rate: string) => (rate.endsWith("x") ? `${rate} points` : "")

export function cardsView(db: DatabaseSync, on = today()) {
  const cards = listCards(db)
  const all = whichCard(db, on)
  const fallback = all.find((g) => g.categoryId === null)
  const sameAsFallback = (g: (typeof all)[number]) =>
    fallback !== undefined &&
    g.categoryId !== null &&
    g.picks[0]?.cardId === fallback.picks[0]?.cardId &&
    g.picks[0]?.effective === fallback.picks[0]?.effective &&
    g.picks[0]?.notes.length === 0
  const folded = all.filter(sameAsFallback).map((g) => g.name)
  const guide = all
    .filter((g) => !sameAsFallback(g))
    .flatMap((g) => {
      const [best, ...rest] = g.picks
      if (!best) return []
      const otherwise =
        g.categoryId !== null && best.notes.length > 0
          ? rest.find((pick) => pick.notes.length === 0)
          : undefined
      return [
        {
          ...g,
          best,
          rest: otherwise ? rest.filter((pick) => pick !== otherwise) : rest,
          otherwise,
          includes: g.categoryId === null ? folded : [],
        },
      ]
    })
  interface Row {
    key: string
    category: string
    when?: string
    pick: (typeof guide)[number]["best"]
    fine: string
    next?: (typeof guide)[number]["best"]
  }
  const rows: Row[] = guide.flatMap((g): Row[] => {
    if (!g.otherwise) {
      return [
        {
          key: g.name,
          category: g.name,
          when: g.includes.length
            ? `Including ${g.includes.join(", ")}`
            : undefined,
          pick: g.best,
          fine: sentence([points(g.best.rate), ...g.best.notes]),
          next: g.rest[0],
        },
      ]
    }
    const condition = scope(g.best.notes)
    return [
      {
        key: g.name,
        category: g.name,
        when: condition ? `${condition} only` : g.best.notes[0],
        pick: g.best,
        fine: sentence([
          points(g.best.rate),
          ...g.best.notes.filter(
            (note, i) => !/\bonly$/i.test(note) && !(i === 0 && !condition)
          ),
        ]),
        next: g.rest[0],
      },
      {
        key: `${g.name}-otherwise`,
        category: "",
        when: condition ? `Other ${g.name.toLowerCase()}` : "After the cap",
        pick: g.otherwise,
        fine: points(g.otherwise.rate),
      },
    ]
  })
  const members = listMembers(db)
  const rewardCategories = listRewardCategories(db)
  return { cards, percent, rows, members, rewardCategories }
}
