import { z } from "astro/zod"

import { inSessionStorage } from "./storage"

const FLASH_KEY = "beka:flash"

const flashSchema = z.object({
  message: z.string(),
  undo: z
    .object({
      action: z.enum(["undoImport", "restartRecurring", "restoreSuggestion"]),
      input: z.object({ id: z.number() }),
    })
    .optional(),
})

export type Flash = z.infer<typeof flashSchema>

export type Undo = NonNullable<Flash["undo"]>

export function reloadWith(message: string, then?: string, undo?: Undo) {
  inSessionStorage((storage) =>
    storage.setItem(FLASH_KEY, JSON.stringify({ message, undo }))
  )
  if (then) window.location.assign(then)
  else window.location.reload()
}

export function takeFlash(): Flash | undefined {
  try {
    const stored = sessionStorage.getItem(FLASH_KEY)
    sessionStorage.removeItem(FLASH_KEY)
    return stored ? flashSchema.safeParse(JSON.parse(stored)).data : undefined
  } catch {
    return undefined
  }
}
