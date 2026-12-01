import { z } from "astro/zod"

const envSchema = z.object({
  BEKA_PASSWORD: z.string().optional(),
  BEKA_HOSTS: z.string().optional(),
  DATA_DIR: z.string().optional(),
})

export interface Config {
  password: string | undefined
  hosts: string[]
  dataDir: string
}

export function readConfig(
  env: Record<string, string | undefined> = process.env
): Config {
  const settings = envSchema.parse(env)
  return {
    password: settings.BEKA_PASSWORD || undefined,
    hosts: (settings.BEKA_HOSTS ?? "")
      .split(",")
      .map((host) => host.trim().toLowerCase())
      .filter(Boolean),
    dataDir: settings.DATA_DIR ?? "data",
  }
}
