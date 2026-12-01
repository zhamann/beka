export function withReferences<
  T extends { categoryId: number | null; accountId: number | null },
>(row: T): (T & { categoryId: number; accountId: number })[] {
  const { categoryId, accountId } = row
  return categoryId === null || accountId === null
    ? []
    : [{ ...row, categoryId, accountId }]
}
