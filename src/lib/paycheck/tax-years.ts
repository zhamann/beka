export const FILING_STATUSES = [
  "single",
  "married_jointly",
  "head_of_household",
] as const

export type FilingStatus = (typeof FILING_STATUSES)[number]

export const isFilingStatus = (value: string): value is FilingStatus =>
  FILING_STATUSES.some((status) => status === value)

export interface WithholdingRow {
  atLeast: number
  base: number
  rate: number
}

export interface TaxYear {
  year: number
  withholding: Record<
    FilingStatus,
    { standard: WithholdingRow[]; checkbox: WithholdingRow[] }
  >
  line1g: Record<FilingStatus, number>
  supplementalRate: number
  supplementalHighThreshold: number
  supplementalHighRate: number
  socialSecurityRate: number
  socialSecurityWageBase: number
  medicareRate: number
  additionalMedicareRate: number
  additionalMedicareThreshold: number
  electiveDeferralLimit: number
  catchUpLimit: number
  superCatchUpLimit: number
  deferral457Limit: number
  hsaLimit: { self: number; family: number }
  hsaCatchUp: number
}

const rows = (table: [number, number, number][]): WithholdingRow[] =>
  table.map(([atLeast, base, rate]) => ({ atLeast, base, rate }))

const TAX_YEAR_2026: TaxYear = {
  year: 2026,
  withholding: {
    married_jointly: {
      standard: rows([
        [0, 0, 0],
        [19_300, 0, 0.1],
        [44_100, 2_480, 0.12],
        [120_100, 11_600, 0.22],
        [230_700, 35_932, 0.24],
        [422_850, 82_048, 0.32],
        [531_750, 116_896, 0.35],
        [788_000, 206_583.5, 0.37],
      ]),
      checkbox: rows([
        [0, 0, 0],
        [16_100, 0, 0.1],
        [28_500, 1_240, 0.12],
        [66_500, 5_800, 0.22],
        [121_800, 17_966, 0.24],
        [217_875, 41_024, 0.32],
        [272_325, 58_448, 0.35],
        [400_450, 103_291.75, 0.37],
      ]),
    },
    single: {
      standard: rows([
        [0, 0, 0],
        [7_500, 0, 0.1],
        [19_900, 1_240, 0.12],
        [57_900, 5_800, 0.22],
        [113_200, 17_966, 0.24],
        [209_275, 41_024, 0.32],
        [263_725, 58_448, 0.35],
        [648_100, 192_979.25, 0.37],
      ]),
      checkbox: rows([
        [0, 0, 0],
        [8_050, 0, 0.1],
        [14_250, 620, 0.12],
        [33_250, 2_900, 0.22],
        [60_900, 8_983, 0.24],
        [108_938, 20_512, 0.32],
        [136_163, 29_224, 0.35],
        [328_350, 96_489.63, 0.37],
      ]),
    },
    head_of_household: {
      standard: rows([
        [0, 0, 0],
        [15_550, 0, 0.1],
        [33_250, 1_770, 0.12],
        [83_000, 7_740, 0.22],
        [121_250, 16_155, 0.24],
        [217_300, 39_207, 0.32],
        [271_750, 56_631, 0.35],
        [656_150, 191_171, 0.37],
      ]),
      checkbox: rows([
        [0, 0, 0],
        [12_075, 0, 0.1],
        [20_925, 885, 0.12],
        [45_800, 3_870, 0.22],
        [64_925, 8_077.5, 0.24],
        [112_950, 19_603.5, 0.32],
        [140_175, 28_315.5, 0.35],
        [332_375, 95_585.5, 0.37],
      ]),
    },
  },
  line1g: { married_jointly: 12_900, single: 8_600, head_of_household: 8_600 },
  supplementalRate: 0.22,
  supplementalHighThreshold: 1_000_000,
  supplementalHighRate: 0.37,
  socialSecurityRate: 0.062,
  socialSecurityWageBase: 184_500,
  medicareRate: 0.0145,
  additionalMedicareRate: 0.009,
  additionalMedicareThreshold: 200_000,
  electiveDeferralLimit: 24_500,
  catchUpLimit: 8_000,
  superCatchUpLimit: 11_250,
  deferral457Limit: 24_500,
  hsaLimit: { self: 4_400, family: 8_750 },
  hsaCatchUp: 1_000,
}

const LATEST_FIGURES = TAX_YEAR_2026

export const TAX_YEARS: Record<number, TaxYear> = {
  [TAX_YEAR_2026.year]: TAX_YEAR_2026,
}

export const LATEST_TAX_YEAR = LATEST_FIGURES.year

export function taxYear(year: number): { figures: TaxYear; current: boolean } {
  const figures =
    TAX_YEARS[year] ??
    TAX_YEARS[Math.min(year, LATEST_TAX_YEAR)] ??
    LATEST_FIGURES
  return { figures, current: figures.year === year }
}
