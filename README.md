# Beka

Beka keeps a household's financial records in one file on your computer: accounts, transactions by category, recurring payments, paystubs, and notes. From them it works out what each month brought in, where it went, which bills repeat, and what needs attention.

It's a command-line tool built for AI agents. You ask your agent a question about your money ("what did we spend on groceries this year?", "which subscriptions went up?", "import this month's statements"), and the agent uses `beka` to look it up or record it. Beka records what happened; it doesn't plan or forecast. Reasoning about the future is the agent's job, working from the facts Beka keeps.

The name is the beka of Exodus 38:26, half a shekel paid by "every one that went to be numbered": money for counting a household.

![Beka's overview page for a made-up household: a typical month's income flowing into recurring payments, other spending, and what's left over, and each month's income beside what went out](docs/screenshots/overview.png)

## Install

Download the archive for your system from the [latest release](https://github.com/zhamann/beka/releases/latest) (macOS on Apple silicon, Linux on x86_64 or arm64), check it against its `.sha256` file, and put `beka` somewhere on your `PATH`:

```sh
shasum -a 256 -c beka-v0.3.0-aarch64-apple-darwin.tar.gz.sha256
tar -xzf beka-v0.3.0-aarch64-apple-darwin.tar.gz
mv beka-v0.3.0-aarch64-apple-darwin/beka /usr/local/bin/
```

Or build it with Rust:

```sh
cargo install --git https://github.com/zhamann/beka
```

## Getting started

```sh
beka init
```

creates the database. Beka finds it in this order:

1. `--db <file>` on the command line,
2. the `BEKA_DB` environment variable,
3. the platform data folder: `~/Library/Application Support/beka/beka.db` on macOS, `~/.local/share/beka/beka.db` on Linux.

The first change each day copies the database into a `backups/` folder beside it, keeping the last 14 days. To restore one, copy it over `beka.db`. A backup holds everything, so keep copies as private as the database, and copy the folder somewhere else if you want backups off the machine.

### Moving from the web app

Earlier versions of Beka were a self-hosted web app. Instead of `beka init`, convert its database (here into the macOS default location):

```sh
mkdir -p ~/Library/Application\ Support/beka
beka convert /path/to/old/beka.db --to ~/Library/Application\ Support/beka/beka.db
```

Convert reads the old file without changing it or the files beside it, and works from a private snapshot, so it's safe while the web app is still running. It refuses to overwrite anything at `--to`, and it builds the new database beside it and moves it into place only when every step has succeeded. Nothing you entered is lost: fields the CLI no longer tracks (balances, card rewards and credits, pay settings, other income, transaction notes) go into the matching record's `details` text or into notes. It prints counts per table, never your data. Add `--dry-run` to see the report without writing anything.

## Using it with an agent

Add one line to your agent's instructions (`AGENTS.md`, `CLAUDE.md`, or wherever it reads them):

```md
Use the `beka` CLI for household finances. Start with `beka search "<task>"`.
```

The agent works in three steps: search for a command, read its fields, run it. For example:

```sh
$ beka search "move a merchant's charges to another category"
[{"command":"recategorize","summary":"Move transactions to another category in bulk: by ids, or every transaction from a merchant."}, …]

$ beka schema recategorize
{"command":"recategorize","fields":[{"name":"category","flag":"--category","type":"id or name","required":true,
  "description":"The category to move them to, by id or name."}, …]}

$ beka recategorize --merchant Costco --category Groceries --dry-run
{"changes":[{"action":"update","table":"transactions","before":{…},"after":{…}}, …]}
```

Every result is JSON on stdout. Errors are one sentence on stderr. Every change accepts `--dry-run` to preview it, and deletes need `--force`. Money is shown in dollars and dates are `YYYY-MM-DD`.

## Commands

| Command | What it does |
| --- | --- |
| `search "<task>"` | Find the commands for a task, best match first. |
| `schema <command>` | A command's fields: name, type, whether it's required, and what it means. |
| `init` | Create the database, or bring it up to date. |
| `overview` | Each month's income, recurring payments, other spending, and what was left over. |
| `spending` | Spending by month and category, with the part that went to recurring payments and each category's average. |
| `income` | Income by month and merchant, with that month's paystubs alongside to explain the paychecks. |
| `recurring` | Bills and subscriptions with their last and next charge and whether one is overdue. `recurring detect`, `add`, `set-status`, `link`, and `unlink` manage them. |
| `status` | What needs attention: transactions not imported lately, uncategorized ones, overdue recurring payments. |
| `import <csv>` | Import categorized transactions, skipping rows already stored. `import guide` prints instructions for the agent preparing the file; `import list` and `import undo` review and reverse imports. |
| `recategorize` | Move transactions to another category, by id or by merchant. |
| `members`, `accounts`, `categories`, `jobs`, `paystubs`, `transactions`, `notes` | `add`, `set`, `rm`, `list`, and `get` for each kind of record; `notes search` finds notes. |
| `sql "<query>"` | Run a read-only SQL query. |
| `render <view> --out <file.html>` | Draw a view as a page for a person to read. |
| `convert <old.db> --to <new.db>` | Convert the web app's database. |

Views take `--on YYYY-MM-DD` to see things as of another day, and the monthly ones take `--from` and `--to` months. `beka <command> --help` explains any of them.

## Pages for people

`beka render overview --out overview.html` (or `spending`, `income`, `recurring`) writes a single HTML file with charts that opens in any browser, offline. It follows your system's light or dark setting.

![Beka's spending page for a made-up household: a typical month split by category, and each category's monthly average](docs/screenshots/spending.png)

## Privacy

Beka is one SQLite file on your machine and a program that reads and writes it. It never connects to the network. What leaves your computer is whatever your agent sends to its model provider, so choose an agent you trust with your finances.

## License

[AGPL-3.0](LICENSE)
