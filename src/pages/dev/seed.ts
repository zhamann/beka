import type { APIRoute } from "astro"

import { loadSeed, readSeed } from "@/server/seed"

export const POST: APIRoute = ({ url }) => {
  if (!import.meta.env.DEV) return new Response("Not found", { status: 404 })
  const file = url.searchParams.get("file")
  if (!file) return new Response("Name a seed with ?file=", { status: 400 })
  try {
    const result = loadSeed(readSeed(file), {
      replace: url.searchParams.get("replace") === "1",
    })
    return Response.json(result)
  } catch (error) {
    return new Response(
      error instanceof Error ? error.message : String(error),
      { status: 400 }
    )
  }
}
