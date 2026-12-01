import type { DatabaseSync } from "node:sqlite"

import { z } from "astro/zod"

import { version } from "../../../package.json"
import { callTool, inputSchema, tools } from "./tools"

export const PROTOCOL_VERSIONS = ["2025-11-25", "2025-06-18", "2025-03-26"]

export const SERVER_INSTRUCTIONS = `Beka holds one household's current finances: income worked out from each job's pay and Form W-4, accounts and balances, loans, credit cards and their rewards, categorized transactions, and recurring payments. It shows current state only; planning and advice are your job.

Before answering, call get_overview. Its reminders list data that's out of date (old balances, transactions not imported, payments that may have ended); tell the person what to update, and use the as-of dates when you rely on a number.

Amounts in results and in the database are integer cents. Tool inputs take dollars and percents, the way a person types them. Transaction amounts are negative for money out.

Every change you make is logged as the agent's in the app's activity log, and daily backups are kept, but confirm with the person before deleting anything or making large changes.`

const requestSchema = z.object({
  jsonrpc: z.literal("2.0"),
  id: z.union([z.string(), z.number(), z.null()]).optional(),
  method: z.string(),
  params: z.record(z.string(), z.unknown()).optional().catch(undefined),
})

type Request = z.infer<typeof requestSchema>

const result = (id: Request["id"], value: unknown) => ({
  jsonrpc: "2.0",
  id,
  result: value,
})
const failure = (
  id: Request["id"] | undefined,
  code: number,
  message: string
) => ({
  jsonrpc: "2.0",
  id: id ?? null,
  error: { code, message },
})

export async function handleMessage(
  db: DatabaseSync,
  message: unknown
): Promise<object | null> {
  const parsed = requestSchema.safeParse(message)
  if (!parsed.success) return failure(null, -32600, "Invalid request")
  const request = parsed.data
  if (request.id === undefined) return null
  switch (request.method) {
    case "initialize": {
      const asked = text(request.params?.protocolVersion)
      return result(request.id, {
        protocolVersion: PROTOCOL_VERSIONS.includes(asked)
          ? asked
          : PROTOCOL_VERSIONS[0],
        capabilities: { tools: { listChanged: false } },
        serverInfo: { name: "beka", title: "Beka", version },
        instructions: SERVER_INSTRUCTIONS,
      })
    }
    case "ping":
      return result(request.id, {})
    case "tools/list":
      return result(request.id, {
        tools: tools.map((tool) => ({
          name: tool.name,
          description: tool.description,
          inputSchema: inputSchema(tool),
          annotations: {
            readOnlyHint: tool.readOnly,
            destructiveHint:
              !tool.readOnly && /delete|undo|revoke/.test(tool.name),
          },
        })),
      })
    case "tools/call": {
      const name = text(request.params?.name)
      return result(
        request.id,
        await callTool(db, name, request.params?.arguments)
      )
    }
    default:
      return failure(request.id, -32601, `Method not found: ${request.method}`)
  }
}

function text(value: unknown): string {
  return typeof value === "string" ? value : ""
}
