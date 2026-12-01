# syntax=docker/dockerfile:1

FROM node:26-slim AS base
WORKDIR /app
COPY package.json bun.lock bunfig.toml ./
COPY tools/lint/package.json tools/lint/
RUN npm install --global --allow-scripts=bun "$(node -p 'require("./package.json").packageManager')"

FROM --platform=$BUILDPLATFORM node:26-slim AS build
WORKDIR /app
COPY package.json bun.lock bunfig.toml ./
COPY tools/lint/package.json tools/lint/
RUN npm install --global --allow-scripts=bun "$(node -p 'require("./package.json").packageManager')"
RUN bun install --frozen-lockfile
COPY . .
RUN bun run build

FROM base AS prod-deps
RUN bun install --frozen-lockfile --production

FROM node:26-slim
RUN apt-get update \
    && apt-get install --yes --no-install-recommends tini \
    && rm -rf /var/lib/apt/lists/*
WORKDIR /app
ENV NODE_ENV=production \
    HOST=0.0.0.0 \
    PORT=4321 \
    DATA_DIR=/data \
    TZ=UTC
RUN mkdir /data && chown node:node /data
COPY --from=prod-deps /app/node_modules ./node_modules
COPY --from=build /app/dist ./dist
COPY package.json LICENSE ./
USER node
VOLUME /data
EXPOSE 4321
HEALTHCHECK --interval=30s --timeout=3s \
  CMD ["node", "-e", "fetch(`http://localhost:${process.env.PORT}/`).then((r) => process.exit(r.ok ? 0 : 1), () => process.exit(1))"]
ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["node", "./dist/server/entry.mjs"]
