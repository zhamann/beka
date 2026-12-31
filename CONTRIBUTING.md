# Contributing

Thanks for helping with Beka. Bug reports, ideas, and pull requests are all welcome.

## Getting started

You need [rustup](https://rustup.rs), which installs the compiler `rust-toolchain.toml` pins. The full check also needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) (`cargo install --locked cargo-deny`) and [shellcheck](https://www.shellcheck.net).

```sh
git config core.hooksPath .githooks   # once per clone: turns on the Git hooks
cargo build
cargo test
```

To try commands by hand, keep the database in a temporary folder so you never touch your own:

```sh
db=$(mktemp -d)/beka.db
cargo run -- --db "$db" init
cargo run -- --db "$db" search "import transactions"
```

To explore a made-up household, run each line of `sample/household.txt`, `sample/recurring.txt` and `sample/paystubs.txt` the same way. The tests build theirs from those files.

## Before opening a pull request

- Read [AGENTS.md](AGENTS.md). It's written for AI coding agents, but it's also the project's conventions for everyone: how commands are designed, how data is stored, and how changes are made.
- Run `bin/verify`, which runs every check CI does and ends with a summary. With the hooks on, each commit runs `tools/check-no-data` and `cargo fmt --check`, and each push runs `bin/verify`.
- Add tests with your change, and update the README when behavior changes.
- Title the PR in [Conventional Commits](https://www.conventionalcommits.org) style (`feat:`, `fix:`, `docs:`, …). PRs are squash-merged, so the title becomes the commit message and the release notes entry.
- Never include real financial data. Use made-up values, like the household in `sample/`. `tools/check-no-data` stops a commit, and fails CI, if it would add a SQLite database, a backup, or anything under `data/` or `local/`.

## Releasing

Set `version` in `Cargo.toml`, run `cargo build` so `Cargo.lock` follows, and merge that change as `chore: release X.Y.Z`.

When it lands on `main`, the release workflow runs CI, builds `beka` for macOS (Apple silicon) and Linux (x86_64 and arm64), publishes the crate to crates.io, and creates the `vX.Y.Z` tag and a GitHub release with the archives, their SHA-256 sums, and generated notes. A failed release can be re-run: it skips what's already published.

Publishing uses crates.io [trusted publishing](https://crates.io/docs/trusted-publishing), so no token is stored. The crate trusts this repository's `release.yml` in the `release` environment, which runs only from `main`.
