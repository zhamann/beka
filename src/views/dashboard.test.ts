import { afterEach, describe, expect, it } from "vitest"

import { dashboardView } from "./dashboard"
import {
  emptyHousehold,
  page,
  SAMPLE_DAY,
  sampleHousehold,
} from "./household.test-utils"

let close = () => {}
afterEach(() => close())

describe("the dashboard", () => {
  it("walks a new household through setup, one step at a time", () => {
    const household = emptyHousehold()
    close = household.close
    const view = dashboardView(household.db, page("/"), SAMPLE_DAY)
    expect(view.started).toBe(false)
    expect(view.steps.every((step) => !step.done)).toBe(true)
    expect(view.nextStep?.href).toBe("/settings#household")
  })

  it("shows this month's spending, biggest categories first", () => {
    const household = sampleHousehold()
    close = household.close
    const view = dashboardView(household.db, page("/"), SAMPLE_DAY)
    expect(view.started).toBe(true)
    expect(view.nextStep).toBeUndefined()
    expect(view.shown).toBe("2026-11")
    expect(view.monthHref("2026-11")).toBe("/")
    expect(view.rows.length).toBeLessThanOrEqual(7)
    expect(view.rows.at(-1)?.name).toBe("Everything else")
    expect(view.rows.reduce((sum, row) => sum + row.spent, 0)).toBe(
      view.totalSpent
    )
  })

  it("shows an earlier month when asked", () => {
    const household = sampleHousehold()
    close = household.close
    const view = dashboardView(
      household.db,
      page("/?month=2026-09"),
      SAMPLE_DAY
    )
    expect(view.shown).toBe("2026-09")
    expect(view.view.current).toBe(false)
    expect(view.monthHref("2026-09")).toBe("/?month=2026-09")
  })

  it("says where a category stands against its average and the pace", () => {
    const household = sampleHousehold()
    close = household.close
    const view = dashboardView(household.db, page("/"), SAMPLE_DAY)
    expect(view.standing(150, 100)).toBe("over")
    expect(view.standing(1, 100)).toBe("ok")
    expect(view.standing(10, 0)).toBe("ok")
    expect(view.fill(150, 100)).toBe(1)
    expect(view.fill(5, 0)).toBe(1)
  })
})
