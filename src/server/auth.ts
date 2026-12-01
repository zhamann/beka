import { scryptSync, timingSafeEqual } from "node:crypto"
import { isIP } from "node:net"

import { readConfig } from "./config"

export const SESSION_COOKIE = "beka_session"

export function householdPassword(): string | undefined {
  return readConfig().password
}

function derive(password: string): Buffer {
  return scryptSync(password, "beka-session-v1", 32)
}

let cached: { password: string; token: string } | undefined

export function sessionToken(password: string): string {
  if (cached?.password !== password)
    cached = { password, token: derive(password).toString("hex") }
  return cached.token
}

function sameText(a: string, b: string): boolean {
  const left = Buffer.from(a)
  const right = Buffer.from(b)
  return left.length === right.length && timingSafeEqual(left, right)
}

export function isSignedIn(
  password: string | undefined,
  cookie: string | undefined
): boolean {
  if (!password) return true
  return cookie !== undefined && sameText(cookie, sessionToken(password))
}

export function checkPassword(password: string, attempt: string): boolean {
  return timingSafeEqual(derive(password), derive(attempt))
}

export const WRONG_PASSWORD_DELAY = 1000
const MAX_WAITING = 10

let waiting = 0
let turn: Promise<unknown> = Promise.resolve()

export async function attemptSignIn(
  password: string,
  attempt: string,
  delay = WRONG_PASSWORD_DELAY
): Promise<"ok" | "wrong" | "busy"> {
  if (waiting >= MAX_WAITING) return "busy"
  waiting++
  const result = turn.then(async () => {
    if (checkPassword(password, attempt)) return "ok" as const
    await new Promise((resolve) => setTimeout(resolve, delay))
    return "wrong" as const
  })
  turn = result.catch(() => undefined)
  try {
    return await result
  } finally {
    waiting--
  }
}

export function isPublicPath(path: string): boolean {
  return (
    path === "/login" ||
    path === "/mcp" ||
    path === "/favicon.svg" ||
    path.startsWith("/_astro/")
  )
}

export function safeNext(next: string | null): string {
  if (!next?.startsWith("/")) return "/"
  const base = "http://beka.invalid"
  const url = new URL(next, base)
  return url.origin === base && !/^\/[/\\]/.test(next) ? next : "/"
}

const PRIVATE_SUFFIXES = [
  ".localhost",
  ".local",
  ".lan",
  ".home",
  ".internal",
  ".home.arpa",
  ".ts.net",
]

export function isTrustedHost(hostname: string, hosts: string[]) {
  const name = hostname.toLowerCase().replace(/^\[|\]$/g, "")
  return (
    isIP(name) !== 0 ||
    name === "localhost" ||
    !name.includes(".") ||
    PRIVATE_SUFFIXES.some((suffix) => name.endsWith(suffix)) ||
    hosts.includes(name)
  )
}
