import type { z } from "astro/zod"

export interface Operation<S extends z.ZodType = z.ZodType, R = unknown> {
  description: string
  input: S
  handler: (input: z.output<S>) => R
}

export type Bound<R> = { issues: z.core.$ZodIssue[] } | { run: () => R }

export function bind<S extends z.ZodType, R>(
  operation: Operation<S, R>,
  input: unknown
): Bound<R> {
  const parsed = operation.input.safeParse(input)
  return parsed.success
    ? { run: () => operation.handler(parsed.data) }
    : { issues: parsed.error.issues }
}

export const op = <S extends z.ZodType, R>(operation: Operation<S, R>) => ({
  ...operation,
  bind: (input: unknown) => bind(operation, input),
})

export const perform = <S extends z.ZodType, R>(
  operation: Operation<S, R>,
  input: unknown
): R => operation.handler(operation.input.parse(input))
