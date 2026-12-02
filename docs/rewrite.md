# Beka as an agent-first CLI

Beka is becoming a single Rust binary, `beka`, that agents drive from a shell. There will be no web app, server, password or MCP endpoint. This file is the spec while the rewrite is underway. At cutover its content moves into AGENTS.md and README, and this file is deleted.

## Protecting real data

The repository is public. Real household data must never enter it, whether as a file, fixture, test, log, PR text or commit message.

- Never open, copy or read a real database or seed: `data/`, `local/`, any `beka.db` outside a temporary directory, or the CLI's default data directory. Code under test opens only `:memory:` or a temporary directory, and its path is passed in.
- Fixtures and test databases come only from the made-up household in `sample/`.
- Git ignores `data/`, `local/` and every SQLite file. `tools/check-no-data` fails both the pre-commit hook and CI if a tracked file is a SQLite database (by extension or by its `SQLite format 3` header), sits under `data/` or `local/`, or is a backup.
- `beka convert` reads the old database read-only. It writes a new file only where it's told to, and it never overwrites. Its output reports counts, never row contents.

## Shape

- `beka search "<task>"` returns up to five `{command, summary}` matches as JSON, best first. It runs locally by keyword ranking over command names, summaries, keywords and field names.
- `beka schema <command>` returns the command's fields as JSON: name, type, whether it's required, and a description.
- Every command is defined once. A single Rust definition produces its flags, its `schema` output, its search entry and its `--help`.
- Results go to stdout as JSON, and nothing else does. Errors go to stderr as one readable sentence, with exit code 1 (2 for a usage error). A mistyped command lists the closest matches.
- Every write accepts `--dry-run`, which runs it in a transaction, prints what would change, then rolls back. Deletes and `import undo` need `--force`.
- The database path comes from `--db`, then `BEKA_DB`, then the platform data directory (`~/Library/Application Support/beka/beka.db` on macOS). It's read only in `main`, and everything below takes it as an argument.
- Views take `--on YYYY-MM-DD` (default today) so tests don't depend on the clock.
- Money is stored as integer cents, in columns named `*_cents`. JSON output shows dollars as numbers with two decimals. Flags take dollars. Dates are `YYYY-MM-DD`.

## Data

The schema starts over at version 1. Tables are `STRICT`, with foreign keys on, and rules live in the schema as `CHECK`, `UNIQUE` and foreign keys. The CLI translates constraint failures into readable errors.

The rule is simple: a column exists only if Beka computes with it. Anything only an agent reads goes in a `details` text field on the record, or in `notes`.

- **members**: name, details.
- **accounts**: name, kind (`checking`, `savings`, `credit_card`, `loan`), owner (member, optional), `interest_rate` (loans), `minimum_payment_cents` (loans), `annual_fee_cents` and `annual_fee_month` (cards), archived, details. A card's rewards, caps, credits and perks, and a loan's type, due day, escrow and terms, all go in details.
- **categories**: name, type (`spending`, `income`, `excluded`). `Uncategorized` is built in and counts as spending.
- **transactions**: date, account, merchant, description, `amount_cents` (negative means money out), category, recurring (optional), import (optional).
- **imports**: when, account, file name, row counts. A file that spans several accounts makes one import per account, so undo works per account. Undoing an import deletes its transactions.
- **recurring**: one merchant charging on a schedule, with the fields detection and linking need, and a status of `active`, `ended` or `dismissed`. Suggestions aren't stored. `not_recurring` records charges someone unflagged so they aren't linked again. A card's annual fee is kept in step as a recurring payment.
- **jobs**: member, employer, deposit account, details. Benefits and employer match go in details.
- **paystubs**: job, date, `gross_cents`, `net_cents`, and `lines` as JSON: `[{name, amount_cents, kind}]`, where kind is `tax`, `pre_tax`, `post_tax` or `employer`. Validated on write. A paystub explains a paycheck (gross pay, taxes, deductions and net). It never counts as income: the paycheck deposit does.
- **notes**: topic, text, created, updated. These hold household facts that don't belong to a record, like retirement accounts, insurance renewals or plans.
- **activity**: filled by triggers on every table. It stores when, table, row id, action, and the before and after rows as JSON. Raw changes are logged too.

## Commands

- **Generic records**: `add`, `set`, `rm`, `list` and `get` work on members, accounts, categories, jobs, paystubs, notes and transactions. `set` on a details field replaces it. `--append-details` adds a paragraph instead.
- **Views** (`overview`, `spending`, `income`, `recurring`, `status`) take `--on` for today, and the monthly ones take `--from` and `--to` months.
- **`overview`**: per month, income (income-category transactions, which include paycheck deposits), recurring, spending and what's left over. All of it comes from recorded data, with no predictions.
- **`spending`**: month by category. Each cell is `{total, recurring}`, the part linked to recurring payments, and each category has its average over complete months. `--category` narrows it to one.
- **`income`**: by month, income transactions by merchant and their total, with that month's paystubs alongside as breakdowns (gross, lines totaled by name, net). Paystubs never add to the total.
- **`recurring`**: payments with their last charge, next expected date and whether they're overdue. `recurring detect` prints candidates. `recurring add`, `recurring set-status` and `recurring link`/`unlink` cover the rest. Unlinking sets `not_recurring`. Detection never stores anything and skips charges covered by a payment in any status, so a dismissed payment stays quiet. `recurring add --amount` sets the reference amount. The amount mode defaults to the average when matching charges swing by more than a tenth of their median. Setting a payment back to active counts as checking it, which clears overdue until the next missed charge.
- **`recategorize`**: moves transactions to a category in bulk, by id or by merchant.
- **`import <csv>`**: duplicates are rows already stored with the same account, date, amount and description, and repeats inside one file are kept. After importing, it links recurring payments and prints detection candidates. `--dry-run` is the preview. `import guide` prints instructions for the agent preparing a file: the categories, the accounts, and each merchant's category history. `import list` shows imports with their ids, and `import undo <id> --force` reverses one. Dates may be `YYYY-MM-DD` or `M/D/YYYY`. A `notes` column is allowed only if it's empty, since transactions no longer keep notes; any problem rejects the whole file with every bad line named. Dry runs list at most 50 changes.
- **`status`**: stale-data reminders with fixed thresholds: no transactions from last month or later, any uncategorized transactions, and active recurring payments more than two intervals (plus tolerance) past their last charge.
- **`notes search "<text>"`**: finds notes.
- **`sql "<query>"`**: opens a read-only connection with an authorizer that allows only reads, plus a five-second limit.
- **`render <overview|spending|income|recurring> --out <file.html>`**: writes a self-contained HTML page with inline SVG in the Daylight look: black ink on white, color kept for money streams and categories, Gabarito for headings and Figtree for text. It needs no network.
- **`convert <old.db> --to <new.db>`**: converts the web app's database (migrations 0001–0009). Every field that's dropped goes into the matching `details` text or a note, so nothing entered is lost. Balances, card bonuses and credits, job tax settings and other income all become text. See [Converting](#converting).
- **Backups**: the first write each day saves a copy with `VACUUM INTO` to `backups/` next to the database, and old copies get pruned.

## Converting

`beka convert` reads only schema version 9, the web app's last, and refuses anything else with a sentence saying why.

**Reading.** It never writes to the old database or the files beside it. If the old database has both a `-wal` and a `-shm` file, convert opens it read-only with `readonly_shm` and no checkpoint on close, then copies it into a temporary snapshot with SQLite's backup API. That snapshot includes changes still in the write-ahead log. Otherwise nothing has the database open, so convert copies the file (and any `-wal`) and checks that their sizes and times didn't change while it copied. A plain read-only open would leave new `-wal` and `-shm` files behind, which is why convert copies instead. It refuses a database with a `-journal` file, because that means a write was interrupted. Everything after that reads from the snapshot.

**Writing.** Convert refuses if `--to` or any of its `-wal`, `-shm` or `-journal` files exist. It builds the new database in a temporary folder beside `--to`, then renames it into place without replacing anything, and only once every step has succeeded. `--dry-run` builds the database the same way, reports on it, and deletes it. The activity triggers are off while it converts, and one activity row records the conversion and its counts afterwards.

**What goes where.** Ids are kept for members, accounts, categories, recurring payments, transactions and jobs, so links stay intact.

- Members keep their names. Birth years go into details.
- Checking, savings, loan and credit card accounts keep their name, kind, owner and archived flag. Their subtype, institution, last four digits, balances ("Balance $X as of DATE", plus earlier balances), archive date and notes go into details. A loan's interest rate (a fraction in the old schema, a percent now) and minimum payment become columns. Its type, due day, original amount and escrow go into details. A card's annual fee and fee month become columns. Its earning rates, point value, bonuses (with caps, conditions and rotating quarters), credits, foreign transaction fee, limit, APR, due day and carries-balance flag go into details.
- Brokerage, retirement, HSA and asset accounts become notes, along with any recurring payment charged to them. If one has transactions, convert refuses and names it.
- Categories keep their names and types, and `Uncategorized` keeps its old id. A note lists the hidden ones.
- Jobs keep their member, employer and deposit account. Pay, schedule, weekend and holiday rule, W-4, state and local tax, deductions, employer contributions, bonus and paycheck splits go into details. Other income becomes notes.
- Recurring payments keep every field and status. Links, `not_recurring` markers and each card's annual-fee payment carry over. Stored suggestions are dropped, and so are links to them.
- An old import could cover several accounts, but an import now belongs to one, so convert splits it into one import per account. Imports with no transactions left go into a note.
- A note lists the transaction notes, as "Transaction ID: text".
- Dropped, and counted in the report: category colors, freshness settings, agent keys, the old activity log, stored recurring suggestions, whether the app or the agent made each import, and reward categories that no card bonus uses.

The report lists counts per table and the kinds of fields that went into details or notes, never row contents.

## Cut

These are gone: the web app, password, trusted hosts, `/mcp`, agent keys, balances and net worth, the paycheck calculator and pay schedules, deposit matching, paycheck splits, other income, member birth years, card credits, bonus tables, reward categories, rotating categories, card APR, limit, due day and carries-balance, transaction notes, category colors, configurable freshness rules, stored recurring suggestions, the JSON seed loader and `/dev/seed`, the backup timer, and tracking "app" vs "agent".

## Phases

Each phase is one PR.

1. **Spec, data guard, fixtures.** Add this file and `tools/check-no-data`. A script run under Vitest against the made-up household writes reference outputs from the TypeScript code as neutral JSON into `fixtures/`. They cover spending by month and category, recurring detection candidates and linking results, import duplicate decisions, and recurring next and overdue dates. It also writes `fixtures/v0-sample.sql`, a text dump of the made-up household in the old schema, for `convert` tests.
2. **Rust skeleton** in `cli/`: schema v1, the command registry, `search`, `schema`, `sql`, the generic record commands, notes, activity triggers, backups, and CI (`cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`).
3. **Logic**: import, recurring, recategorize, the views and status, matched against `fixtures/`.
4. **`render`.**
5. **`convert`**, tested against `fixtures/v0-sample.sql`.
6. **Cutover**: delete the TypeScript app, move the crate to the repo root, rewrite AGENTS.md and README, release binaries for macOS arm64 and Linux x86_64/arm64 instead of the Docker image, and delete this file.

## Code

- Use rusqlite with SQLite bundled, and clap.
- No comments, apart from a single-line `// WARNING:` for a hazard.
- Tests use a real SQLite database, in memory or in a temporary directory. Put tests beside their subject. Never read or write environment variables in tests.
- Conventional Commits, one PR per phase, branch `<type>/<short-description>`.
