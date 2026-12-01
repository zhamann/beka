import { describe, expect, it } from "vitest"

import { sessionToken } from "@/server/auth"

import { loginView } from "./login"

const url = new URL("https://beka.local/login?next=/spending")
const post = (body: string) =>
  new Request(url, {
    method: "POST",
    headers: { "Content-Type": "application/x-www-form-urlencoded" },
    body,
  })

describe("the sign-in page", () => {
  it("sends visitors on when there's no password", async () => {
    expect(await loginView(new Request(url), url, undefined)).toEqual({
      kind: "redirect",
      to: "/spending",
    })
  })

  it("shows the form", async () => {
    expect(await loginView(new Request(url), url, "hunter2")).toMatchObject({
      kind: "form",
      failed: false,
      status: 200,
    })
  })

  it("signs in with the household password", async () => {
    expect(await loginView(post("password=hunter2"), url, "hunter2")).toEqual({
      kind: "signed-in",
      to: "/spending",
      cookie: {
        name: "beka_session",
        value: sessionToken("hunter2"),
        options: {
          path: "/",
          httpOnly: true,
          sameSite: "lax",
          secure: true,
          maxAge: 60 * 60 * 24 * 400,
        },
      },
    })
  })

  it("refuses a wrong password", async () => {
    expect(
      await loginView(post("password=nope"), url, "hunter2")
    ).toMatchObject({ kind: "form", failed: true, status: 401 })
  })

  it("refuses a body too large to be a password", async () => {
    expect(
      await loginView(post(`password=${"x".repeat(70_000)}`), url, "hunter2")
    ).toEqual({ kind: "too-large" })
  })
})
