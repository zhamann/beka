# Contributing

Thanks for helping with Beka. Bug reports, ideas, and pull requests are all welcome.

## Getting started

Requires Node 26 and Bun.

```sh
bun install
bun dev
curl -X POST 'localhost:4321/dev/seed?file=sample/seed.json'   # in another terminal: a made-up household to work with
```

## Before opening a pull request

- Read [AGENTS.md](AGENTS.md). It's written for AI coding agents, but it's also the project's conventions for everyone: the stack, UI rules, how data is stored, and how changes are made.
- Run `bun run verify`, the checks CI runs. `bun install` turns on Git hooks that format and lint staged files on commit, and run `verify` on push.
- Add tests with your change, and update the README when behavior changes.
- Title the PR in [Conventional Commits](https://www.conventionalcommits.org) style (`feat:`, `fix:`, `docs:`, …). PRs are squash-merged, so the title becomes the commit message and the release notes entry.
- Never include real financial data. Use made-up values, like the household in `sample/`. `tools/check-no-data` stops a commit, and fails CI, if it would add a SQLite database, a backup, or anything under `data/` or `local/`.

## Releasing

1. Set `version` in `package.json` and merge that change.
2. Tag the merge commit `v<version>` and push the tag.

The release workflow runs CI, publishes a multi-platform image to `ghcr.io/zhamann/beka`, and creates a GitHub release with generated notes.
