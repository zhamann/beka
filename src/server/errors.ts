export type BekaErrorCode =
  "not-found" | "duplicate-name" | "in-use" | "invalid" | "data-full"

export class BekaError extends Error {
  constructor(
    readonly code: BekaErrorCode,
    message: string
  ) {
    super(message)
  }
}

export const SQLITE_CONSTRAINT_FOREIGNKEY = 787
export const SQLITE_CONSTRAINT_UNIQUE = 2067
export const SQLITE_CONSTRAINT_TRIGGER = 1811

export function translate(
  error: unknown,
  errors: Partial<Record<number, BekaError>>
): never {
  const code =
    typeof error === "object" &&
    error !== null &&
    "errcode" in error &&
    typeof error.errcode === "number"
      ? error.errcode
      : -1
  throw errors[code] ?? error
}

export function notFound(what: string): BekaError {
  return new BekaError("not-found", `That ${what} no longer exists.`)
}
