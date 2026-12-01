import { z } from "astro/zod"
import {
  Bar,
  BarChart,
  CartesianGrid,
  Rectangle,
  ReferenceLine,
  type RectangleProps,
  XAxis,
  YAxis,
} from "recharts"

import {
  ChartContainer,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig,
} from "@/components/ui/chart"
import { formatMoney } from "@/lib/money"
import { formatMonth, monthAbbreviation } from "@/lib/months"

const config = {
  spent: { label: "Spent", color: "var(--chart-bar)" },
} satisfies ChartConfig

const tick = { fill: "var(--muted-foreground)", fontSize: 14 }

const monthPoint = z.object({ month: z.string() })

function amount(value: unknown) {
  return (
    <span className="font-medium tabular-nums">
      {formatMoney(Number(value))}
    </span>
  )
}

function MonthBar({
  current,
  payload,
  ...props
}: RectangleProps & { current?: string; payload?: unknown }) {
  const isCurrent =
    current !== undefined &&
    monthPoint.safeParse(payload).data?.month === current
  return (
    <Rectangle
      {...props}
      fillOpacity={isCurrent ? 0.3 : 1}
      stroke={isCurrent ? "var(--color-spent)" : undefined}
      strokeDasharray={isCurrent ? "3 2" : undefined}
    />
  )
}

export function niceTicks(max: number, count = 4): number[] {
  if (max <= 0) return [0]
  const rough = max / 100 / count
  const power = 10 ** Math.floor(Math.log10(rough))
  const step =
    ([1, 2, 2.5, 5, 10].find((m) => m * power >= rough) ?? 10) * power * 100
  const steps = Math.ceil(max / step)
  return Array.from({ length: steps + 1 }, (_, i) => i * step)
}

export function SpendingChart({
  months,
  average,
  current,
}: {
  months: { month: string; spent: number }[]
  average: number
  current?: string
}) {
  const ticks = niceTicks(Math.max(average, ...months.map((m) => m.spent)))
  const firstYear = months[0]?.month.slice(0, 4)
  const lastYear = months.at(-1)?.month.slice(0, 4)
  const spansYears = firstYear !== lastYear
  const label = (month: string, index: number) =>
    spansYears && (index === 0 || month.endsWith("-01"))
      ? `${monthAbbreviation(month)} '${month.slice(2, 4)}`
      : monthAbbreviation(month)
  return (
    <ChartContainer config={config} className="aspect-auto h-56 w-full">
      <BarChart
        title="Spending each month"
        desc={`Monthly spending, with the ${formatMoney(average, { whole: true })} monthly average marked. Use the arrow keys to step through the months.`}
        data={months}
        margin={{ top: 8, right: 8, left: 8, bottom: 0 }}
        barCategoryGap="20%"
      >
        <CartesianGrid vertical={false} />
        <XAxis
          dataKey="month"
          tickLine={false}
          axisLine={false}
          tickMargin={8}
          interval="equidistantPreserveStart"
          tick={tick}
          tickFormatter={label}
        />
        <YAxis
          tickLine={false}
          axisLine={false}
          width={56}
          tick={tick}
          ticks={ticks}
          domain={[0, ticks.at(-1)!]}
          tickFormatter={(cents: number) => formatMoney(cents, { whole: true })}
        />
        <ChartTooltip
          cursor={{ fill: "var(--muted)", opacity: 0.5 }}
          content={
            <ChartTooltipContent
              labelFormatter={(_, payload) => {
                const month =
                  monthPoint.safeParse(payload?.[0]?.payload).data?.month ?? ""
                return month === current
                  ? `${formatMonth(month, "long")} so far`
                  : formatMonth(month, "long")
              }}
              formatter={amount}
            />
          }
        />
        <ReferenceLine
          y={average}
          stroke="var(--foreground)"
          strokeOpacity={0.6}
          strokeDasharray="4 4"
          strokeWidth={1}
        />
        <Bar
          dataKey="spent"
          fill="var(--color-spent)"
          radius={[4, 4, 0, 0]}
          maxBarSize={24}
          shape={<MonthBar current={current} />}
        />
      </BarChart>
    </ChartContainer>
  )
}
