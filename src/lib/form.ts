export function text(form: FormData, name: string): string {
  const value = form.get(name)
  return typeof value === "string" ? value.trim() : ""
}

export function optionalNumber(form: FormData, name: string): number | null {
  const value = text(form, name).replace(/[$,%\s]/g, "")
  return value === "" ? null : Number(value)
}

export function number(form: FormData, name: string): number {
  return optionalNumber(form, name) ?? 0
}

export function optionalId(form: FormData, name: string): number | null {
  const value = text(form, name)
  return value === "" ? null : Number(value)
}

export function checked(form: FormData, name: string): boolean {
  return form.get(name) === "on"
}

export function oneOf<const T extends string>(
  options: readonly T[],
  value: string,
  fallback: T
): T {
  return options.find((option) => option === value) ?? fallback
}
