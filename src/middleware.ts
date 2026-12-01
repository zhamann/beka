import type { MiddlewareHandler } from "astro"

import {
  isPublicPath,
  isSignedIn,
  isTrustedHost,
  SESSION_COOKIE,
} from "@/server/auth"
import { scheduleBackups } from "@/server/backups"
import { readConfig, type Config } from "@/server/config"

export const securityHeaders = {
  "Content-Security-Policy":
    "frame-ancestors 'none'; base-uri 'self'; form-action 'self'; object-src 'none'",
  "X-Frame-Options": "DENY",
  "X-Content-Type-Options": "nosniff",
  "Referrer-Policy": "same-origin",
}

const requireSignIn = async (
  { password, hosts }: Config,
  context: Parameters<MiddlewareHandler>[0],
  next: () => Promise<Response>
): Promise<Response> => {
  const { hostname, pathname, search } = context.url
  if (!password && !isTrustedHost(hostname, hosts)) {
    return new Response(
      `Without a password, Beka only answers at private addresses. To use ${hostname}, add it to BEKA_HOSTS or set BEKA_PASSWORD.`,
      { status: 403 }
    )
  }
  const signedIn = isSignedIn(
    password,
    context.cookies.get(SESSION_COOKIE)?.value
  )
  if (signedIn || isPublicPath(pathname)) return next()
  if (context.request.method !== "GET" || pathname.startsWith("/_actions/")) {
    return new Response("Sign in first.", { status: 401 })
  }
  return context.redirect(
    `/login?next=${encodeURIComponent(pathname + search)}`
  )
}

export const handleRequest =
  (config: Config): MiddlewareHandler =>
  async (context, next) => {
    const response = await requireSignIn(config, context, next)
    for (const [name, value] of Object.entries(securityHeaders)) {
      response.headers.set(name, value)
    }
    return response
  }

export const onRequest: MiddlewareHandler = (context, next) => {
  scheduleBackups()
  return handleRequest(readConfig())(context, next)
}
