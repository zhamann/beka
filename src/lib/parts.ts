export type Tone = 1 | 2 | 3 | 4

export interface Part {
  label: string
  amount: number
  tone: Tone
  fill?: string
}

export const TONES: Record<Tone, string> = {
  1: "bg-chart-1",
  2: "bg-chart-2",
  3: "bg-chart-3",
  4: "bg-chart-4",
}
