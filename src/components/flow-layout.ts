import type { CentsPerMonth } from "@/lib/money"

export const TONES = {
  recurring: { bar: "bg-recurring", band: "fill-recurring" },
  spending: { bar: "bg-spending", band: "fill-spending" },
  "left-over": { bar: "bg-left-over", band: "fill-left-over" },
}

export interface Source {
  label: string
  detail?: string
  amount: CentsPerMonth
}

export interface Part {
  label: string
  amount: CentsPerMonth
  detail?: string
  share?: string
  href?: string
  tone: keyof typeof TONES
}

const FULL = 224

const GAP = 12

const LABEL = 56

const band = (from: number, to: number, size: number) =>
  `M0,${from.toFixed(1)} C50,${from.toFixed(1)} 50,${to.toFixed(1)} 100,${to.toFixed(1)} L100,${(to + size).toFixed(1)} C50,${(to + size).toFixed(1)} 50,${(from + size).toFixed(1)} 0,${(from + size).toFixed(1)} Z`

export function flowLayout({
  income,
  sources,
  parts,
}: {
  income: CentsPerMonth
  sources: Source[]
  parts: Part[]
}) {
  const shownParts = parts.filter((part) => part.amount > 0)
  const topSources = sources.slice(0, 4)
  const rest = sources.slice(4)
  const shownSources = [
    ...topSources,
    ...(rest.length
      ? [
          {
            label: `${rest.length} more`,
            amount: rest.reduce((sum, source) => sum + source.amount, 0),
          },
        ]
      : []),
  ]

  const total = Math.max(
    income,
    shownParts.reduce((sum, part) => sum + part.amount, 0)
  )
  const scale = FULL / total
  const incomeHeight = income * scale

  const stack = <T>(
    items: T[],
    heightOf: (item: T) => number,
    minSlot: number
  ) => {
    let top = 0
    const nodes = items.map((item) => {
      const height = heightOf(item)
      const slot = Math.max(height, minSlot)
      const node = { item, slot, top: top + (slot - height) / 2, height }
      top += slot + GAP
      return node
    })
    return { nodes, height: Math.max(top - GAP, 0) }
  }
  const sourceTotal = shownSources.reduce(
    (sum, source) => sum + source.amount,
    0
  )
  const left = stack(
    shownSources,
    (source) => (source.amount / sourceTotal) * incomeHeight,
    44
  )
  const right = stack(shownParts, (part) => part.amount * scale, 72)
  const height = Math.max(left.height, right.height, incomeHeight)
  const leftOffset = (height - left.height) / 2
  const rightOffset = (height - right.height) / 2
  const incomeTop = (height - incomeHeight) / 2
  const headroom = Math.max(LABEL - incomeTop, 0)

  let into = incomeTop
  const sourceBands = left.nodes.map((node) => {
    const path = band(leftOffset + node.top, into, node.height)
    into += node.height
    return path
  })
  let out = incomeTop
  let unspent = incomeHeight
  const partBands = right.nodes.map((node) => {
    const size = Math.min(node.height, unspent)
    const path = band(out, rightOffset + node.top, size)
    out += size
    unspent -= size
    return { path, tone: TONES[node.item.tone] }
  })
  return {
    GAP,
    incomeHeight,
    left,
    right,
    height,
    leftOffset,
    rightOffset,
    incomeTop,
    headroom,
    sourceBands,
    partBands,
  }
}
