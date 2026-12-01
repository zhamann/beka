import { readBody } from "@/server/body"
import {
  attemptSignIn,
  householdPassword,
  safeNext,
  SESSION_COOKIE,
  sessionToken,
} from "@/server/auth"

const BODY_LIMIT = 64 * 1024
const SESSION_DAYS = 400

export type LoginOutcome =
  | { kind: "redirect"; to: string }
  | { kind: "too-large" }
  | {
      kind: "signed-in"
      to: string
      cookie: {
        name: string
        value: string
        options: {
          path: string
          httpOnly: boolean
          sameSite: "lax"
          secure: boolean
          maxAge: number
        }
      }
    }
  | {
      kind: "form"
      failed: boolean
      busy: boolean
      status: number
    }

export async function loginView(
  request: Request,
  url: URL,
  password = householdPassword()
): Promise<LoginOutcome> {
  const next = safeNext(url.searchParams.get("next"))
  if (!password) return { kind: "redirect", to: next }
  if (request.method !== "POST")
    return { kind: "form", failed: false, busy: false, status: 200 }
  const body = await readBody(request, BODY_LIMIT)
  if (!body) return { kind: "too-large" }
  const form = new URLSearchParams(new TextDecoder().decode(body))
  const result = await attemptSignIn(password, form.get("password") ?? "")
  if (result === "ok") {
    return {
      kind: "signed-in",
      to: next,
      cookie: {
        name: SESSION_COOKIE,
        value: sessionToken(password),
        options: {
          path: "/",
          httpOnly: true,
          sameSite: "lax",
          secure: url.protocol === "https:",
          maxAge: 60 * 60 * 24 * SESSION_DAYS,
        },
      },
    }
  }
  return {
    kind: "form",
    failed: result === "wrong",
    busy: result === "busy",
    status: result === "busy" ? 429 : 401,
  }
}
