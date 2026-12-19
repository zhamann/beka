# Beka

Beka is an open-source personal finance tool for AI agents. It keeps a household's financial records in one SQLite file on your computer: accounts, transactions by category, recurring payments, paystubs, and notes. From them it works out what each month brought in, where it went, which bills repeat, and what needs attention.

It's a command-line tool, and it works with any agent that can run one, such as Claude Code or Codex. You ask your agent a question about your money ("what did we spend on groceries this year?", "which subscriptions went up?", "import this month's statements"), and the agent uses `beka` to look it up or record it. It never asks for a bank login, because transactions come in from the CSV files your bank exports. Beka records what happened; it doesn't plan or forecast. Reasoning about the future is the agent's job, working from the facts Beka keeps.

The name is the beka of Exodus 38:26, half a shekel paid by "every one that went to be numbered": money for counting a household.

![Beka's overview page for a made-up household, showing a typical month's income flowing into recurring payments, other spending, and what's left over, with each month's income beside what went out](docs/screenshots/overview.png)

## Install

Download the archive for your system from the [latest release](https://github.com/zhamann/beka/releases/latest) (macOS on Apple silicon, Linux on x86_64 or arm64), check it against its `.sha256` file, and put `beka` somewhere on your `PATH`. For v0.4.0 on a Mac:

```sh
shasum -a 256 -c beka-v0.4.0-aarch64-apple-darwin.tar.gz.sha256
tar -xzf beka-v0.4.0-aarch64-apple-darwin.tar.gz
mv beka-v0.4.0-aarch64-apple-darwin/beka /usr/local/bin/
```

Or build it with Rust:

```sh
cargo install beka
```

## Getting started

```sh
beka init
```

creates the database. Beka finds it in this order:

1. `--db <file>` on the command line,
2. the `BEKA_DB` environment variable,
3. the platform data folder: `~/Library/Application Support/beka/beka.db` on macOS, `~/.local/share/beka/beka.db` on Linux.

The first change each day copies the database into a `backups/` folder beside it, keeping the newest 14. To restore one, copy it over `beka.db`. A backup holds everything, so keep copies as private as the database, and copy the folder somewhere else if you want backups off the machine.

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

Notes carry what the records don't show yet, so you don't have to tell each new agent again. Tell an agent "my partner's paychecks go to an account that isn't in Beka yet" or "we start a monthly donation in March", and it saves a note. `overview`, `spending`, `income`, and `status` include every note in their results, so the next agent sees it.

## Getting your transactions in

Export a CSV from your bank or card and ask your agent to import it. The agent runs `beka import guide`, which tells it how to turn any bank's export into the columns Beka reads and which categories and merchant names you already use. Then it previews the file it prepared and imports it:

```sh
beka import december.csv --dry-run
beka import december.csv
```

Beka skips transactions it already has, so overlapping exports are fine. `beka import list` shows past imports, and `beka import undo <id>` takes one back.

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

Views take `--on YYYY-MM-DD` to see things as of another day, and the monthly ones take `--from` and `--to` months. `beka <command> --help` explains any of them.

## Pages for people

`beka render overview --out overview.html` (or `spending`, `income`, `recurring`) writes a single HTML file with charts that opens in any browser, offline. It follows your system's light or dark setting.

![Beka's spending page for a made-up household, showing a typical month split by category and each category's monthly average](docs/screenshots/spending.png)

## Privacy

Beka is one SQLite file on your machine and a program that reads and writes it. It never connects to the network. What leaves your computer is whatever your agent sends to its model provider, so choose an agent you trust with your finances.

## How it compares

[Actual Budget](https://actualbudget.org) and [Firefly III](https://www.firefly-iii.org) are open-source finance apps with screens you open and work in yourself. Choose one of them if you want to set budgets, or to sit down with your accounts in a full app. Beka has no budgets, no bank sync, and nothing to host. It suits you if you'd rather ask an agent about your money than keep up with another app.

A spreadsheet or a folder of CSV files works with an agent too, until the agent has to reread and re-add all of it for every question. Beka does the arithmetic the same way every time, can preview any change before making it, and logs every change it makes.

## Author

Built by [Zac Hamann](https://zhamann.com), with a [write-up](https://zhamann.com/projects/beka/) of how it's built. Zac also makes [jethro](https://github.com/zhamann/jethro), which is cron for AI agents, [yehi](https://github.com/zhamann/yehi), which renders video from JSON on the GPU, and [manna](https://github.com/zhamann/manna), a self-hosted recipe app.

## License

[AGPL-3.0](LICENSE)
