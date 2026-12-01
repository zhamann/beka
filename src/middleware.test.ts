import { describe, expect, it } from "vitest"

import { handleRequest, securityHeaders } from "./middleware"
import { sessionToken } from "./server/auth"
import type { Config } from "./server/config"

function context(
  path: string,
  { method = "GET", cookie = "", origin = "http://localhost:4321" } = {}
) {
  const url = new URL(path, origin)
  return {
    url,
    request: new Request(url, { method }),
    cookies: { get: () => (cookie ? { value: cookie } : undefined) },
    redirect: (to: string) =>
      new Response(null, { status: 302, headers: { Location: to } }),
  } as unknown as Parameters<ReturnType<typeof handleRequest>>[0]
}

const run = async (
  ctx: Parameters<ReturnType<typeof handleRequest>>[0],
  settings: Partial<Config> = {}
) =>
  (await handleRequest({
    password: undefined,
    hosts: [],
    dataDir: "data",
    ...settings,
  })(ctx, () => Promise.resolve(new Response("ok")))) as Response

const withPassword = { password: "hunter2" }

describe("middleware", () => {
  it("adds the security headers to every response", async () => {
    const response = await run(context("/"))
    for (const [name, value] of Object.entries(securityHeaders)) {
      expect(response.headers.get(name)).toBe(value)
    }
  })

  it("lets everyone in when no password is set", async () => {
    expect((await run(context("/settings"))).status).toBe(200)
  })

  it.each([
    "http://192.168.1.20:4321",
    "http://[::1]:4321",
    "http://nas:4321",
    "http://beka.home.arpa",
    "https://beka.tail1234.ts.net",
  ])("answers at the private address %s without a password", async (origin) => {
    expect((await run(context("/", { origin }))).status).toBe(200)
  })

  it("answers elsewhere only at listed hosts or with a password", async () => {
    const outside = { origin: "http://rebind.example.com:4321" }
    expect((await run(context("/", outside))).status).toBe(403)

    const hosts = ["rebind.example.com", "other.example.com"]
    expect((await run(context("/", outside), { hosts })).status).toBe(200)

    expect((await run(context("/", outside), withPassword)).status).toBe(302)
  })

  it("sends signed-out visitors to the sign-in page", async () => {
    const response = await run(context("/settings?tab=1"), withPassword)
    expect(response.status).toBe(302)
    expect(response.headers.get("Location")).toBe(
      "/login?next=%2Fsettings%3Ftab%3D1"
    )
    expect(response.headers.get("X-Frame-Options")).toBe("DENY")
  })

  it("refuses signed-out changes", async () => {
    const response = await run(
      context("/_actions/createMember", { method: "POST" }),
      withPassword
    )
    expect(response.status).toBe(401)
  })

  it("lets signed-in devices and the sign-in page through", async () => {
    const cookie = sessionToken("hunter2")
    expect((await run(context("/", { cookie }), withPassword)).status).toBe(200)
    expect((await run(context("/login"), withPassword)).status).toBe(200)
    expect(
      (await run(context("/", { cookie: "stale" }), withPassword)).status
    ).toBe(302)
  })
})
