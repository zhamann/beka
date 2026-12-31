# Beka

Beka is a command-line tool, `beka`, that keeps a household's financial records in one local SQLite file: accounts, transactions by category, recurring payments, paystubs, and notes. It records what happened and computes views from it (monthly income and spending, recurring payments, what needs attention); it doesn't plan or forecast. AI agents are its main users: they find commands with `beka search`, read their fields with `beka schema`, and run them. People read its views as JSON through an agent, or as HTML pages from `beka render`.

Every optional detail stays optional, since Beka is for any household.

## Real data

The repository is public. Real household data must never enter it, whether as a file, fixture, test, log, PR text, or commit message.

- Never open, list, copy, or read a real database or seed: `data/`, `local/`, any `beka.db` outside a temporary directory, or the platform data folder (`~/Library/Application Support/beka` on macOS, `~/.local/share/beka` on Linux). Run the binary only with `--db` pointing into a temporary directory.
- Fixtures and test databases come only from the made-up household in `sample/` and the expected output in `fixtures/`.
- Git ignores `data/`, `local/`, `backups/`, and every SQLite file. `tools/check-no-data`, run by the pre-commit hook and first in `bin/verify`, fails if a tracked file is a SQLite database (by name or by its `SQLite format 3` header), sits under `data/` or `local/`, or is a backup. `tests/check_no_data.rs` tests it.
- Commands that touch personal files report counts, never row contents.

## Stack

- Rust (2024 edition), one crate at the repo root. rusqlite with SQLite bundled; clap for parsing. No `unsafe`.
- `rust-toolchain.toml` pins the compiler for development, CI and releases, and Dependabot updates it.
- Hooks live in `.githooks` (enable them with `git config core.hooksPath .githooks`): pre-commit runs `tools/check-no-data` and `cargo fmt --check`; pre-push runs `bin/verify`.

## Commands

- `bin/verify`: every check CI runs, in order, stopping at the first failure: `tools/check-no-data`, `cargo fmt --check`, clippy with `-D warnings`, the tests, `cargo deny check` (advisories, licenses, banned crates and sources, set in `deny.toml`) and shellcheck. Run it after a change and read its whole output, not a `grep` or `tail` of it; it ends with a summary. It needs cargo-deny and shellcheck, and says how to install whichever is missing.
- Don't silence a lint. If one is wrong for Beka, say so in the pull request. `Cargo.toml` lists the extra clippy rules and `clippy.toml` their limits: no `unwrap`, `expect` or `panic` outside tests, no `_` arm on an enum, no `bool` parameters, and functions of at most 60 lines.

## Code

- No comments, apart from a single-line `// WARNING:` for a hazard someone will step on again. Make the code explain itself with names, types, and small functions. Reasons go in the pull request.
- Parse anything from outside or from storage (flags, CSV files, stored JSON, the old database) into checked values instead of trusting its shape.
- Read settings (`--db`, `BEKA_DB`, the platform folder, the clock) only in `main`. Everything below takes the database path and `on` (today) as arguments.

## Tests

- Use the real implementation: a real SQLite database, in memory or in a temporary directory, driven through the app's own commands. Never read or write environment variables in a test.
- Put unit tests beside their subject (`#[cfg(test)]` in the module, or `tests.rs` beside it). `tests/` holds the tests that run the built binary.
- Build households with `src/household.rs`, which runs commands written as one line. The made-up household is a list of such commands in `sample/`, split into `household.txt`, `recurring.txt` and `paystubs.txt`. `src/fixtures.rs` checks what the views print for it against `fixtures/`.
- Tests run as of 2026-11-06, whatever the day.

## Command design

- Each command is defined once in Rust, with a summary written for an AI agent and keywords for search. That one definition produces its flags, its `schema` output, its `search` entry, and its `--help`. `src/registry.rs` lists them all.
- Results go to stdout as JSON, and nothing else does. Errors go to stderr as one readable sentence, with exit code 1 (2 for a usage error). A mistyped command lists the closest matches.
- Every write takes `--dry-run`, which runs it in a transaction, prints what would change, and rolls back. Deletes and `import undo` need `--force`.
- Views take `--on YYYY-MM-DD` (default today) so results and tests don't depend on the clock; monthly views also take `--from` and `--to` months.
- Money is stored as integer cents in columns named `*_cents`. JSON output shows dollars as numbers with two decimals, and flags take dollars. Dates are `YYYY-MM-DD` text.

## Data

- A column exists only if Beka computes with it. Anything only a person or an agent reads goes in the record's `details` text or in `notes`. `set` replaces `details`; `--append-details` adds a paragraph.
- Tables are `STRICT` with foreign keys on, and the schema enforces the rules with `CHECK`, `UNIQUE`, and foreign keys. `src/constraint.rs` turns violations into sentences a person can read.
- Triggers on every table fill `activity` with when, table, row id, action, and the row before and after as JSON, so every change is logged however it was made.
- Schema changes are new numbered files in `migrations/`, applied in order whenever a command opens the database. Never edit a shipped migration.
- The first write each day copies the database into `backups/` beside it with `VACUUM INTO`, keeping the newest 14.

## Transactions and imports

- Amounts are cents with negative meaning money out. A category's type (`spending`, `income`, `excluded`) decides where its transactions count; `Uncategorized` is built in and counts as spending.
- `import <csv>` takes date, merchant, description, amount, category, and account columns; dates may be `YYYY-MM-DD` or `M/D/YYYY`. Any problem rejects the whole file and names every bad line. Duplicates are rows already stored with the same account, date, amount, and description; repeats inside one file are kept. `--dry-run` is the preview.
- One file that spans several accounts makes one import per account, so `import undo` works per account.
- `import guide` builds the instructions for the agent preparing a file from the current categories, accounts, and each merchant's category history.

## Recurring

- A recurring payment is one merchant charging on a schedule, with a status of `active`, `ended`, or `dismissed`. Linking a transaction to it is what flags it; its category doesn't change. Unlinking records `not_recurring`, so the charge isn't linked again.
- Imports link charges to recurring payments, then print detection candidates. Detection never stores anything, and it skips charges covered by a payment in any status, so a dismissed payment stays quiet.
- A card's annual fee is kept in step as a recurring payment whenever the card is saved.

## Income and paystubs

- Income is the transactions in income categories, paycheck deposits among them.
- A paystub explains a paycheck (gross pay, taxes, deductions, and net, with `lines` of kind `tax`, `pre_tax`, `post_tax`, or `employer`). It never adds to income: the deposit does.

## Render

`beka render <overview|spending|income|recurring> --out <file.html>` writes one self-contained page with inline SVG and embedded fonts, and needs no network. The look is Daylight: black ink on white sheets, with color kept for money. The chrome is neutral; the only hues are the money streams (income, recurring, spending, left over) and each spending category's color. Headings and big figures use Gabarito, everything else Figtree. Totals sit under a heavy rule, subtotals under a light one, and money coming in is green. Styles live in `assets/page.css`.

## Git and pull requests

- All changes land through pull requests; never push to `main`.
- Branch names: `<type>/<short-description>`, e.g. `feat/budget-view`.
- PR titles and commit messages follow Conventional Commits (`feat:`, `fix:`, `chore:`, `build:`, `docs:`, `test:`, `refactor:`).
- PRs are squash-merged once CI passes.
- Each PR tests the behavior it changes, and updates README when it changes what README documents. Keep a test only if a realistic mistake would fail it and nothing else would catch that mistake; a change that alters no behavior, such as copy or a constant, needs no test.
- To release, land a `chore: release X.Y.Z` pull request that raises the version in `Cargo.toml` and `Cargo.lock`. Once it's on `main`, the release workflow runs CI, builds the binaries, publishes to crates.io and makes the GitHub release. If it fails, re-run it: it skips what's already published.
