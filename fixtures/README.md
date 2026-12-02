# Reference fixtures

What the old TypeScript web app computed for the made-up household in `sample/`, kept so the Rust code can check it still gets the same answers. Money is integer cents in fields named `*_cents` (negative is money out), dates are `YYYY-MM-DD`, and records are named rather than numbered. Views use `on` 2026-11-06.

- `spending.json`: spending by month and category from the first transaction's month through `on`'s month, which is still in progress. Only `spending` categories count, `Uncategorized` among them; `income` and `excluded` ones don't. It's given without and with charges linked to recurring payments, with each category's and each month's average over complete months. `category_types` lists every category's type.
- `recurring-detection.json`: recurring candidates as of `on`. `before_any_recurring` is the household with its transactions imported and no recurring payments except card fees; `sample_household` is the whole household, whose confirmed payments cover the rest. Stored suggestions are left out, since the rewrite doesn't store them.
- `recurring-links.json`: every recurring payment that isn't a suggestion, with the settings linking uses and the transactions linked to it.
- `recurring-status.json`: each active or ended payment's last charge, next expected charge, amount and whether it's overdue, on 2026-11-06 (nothing is overdue) and on 2027-01-31 (the monthly bills are).
- `import-duplicates.csv`: an upload made from the household's own rows: exact duplicates of stored rows, one with another date format and description case, near misses (another description, account or amount), and a repeat within the file.
- `import-duplicates.json`: which rows of `import-duplicates.csv` import into the household and which are skipped as duplicates, with the totals added and skipped.
- `v0-sample.sql`: the whole household as a SQL dump in the web app's schema (migrations 0001 to 0009, `user_version` 9), for testing `beka convert`. Timestamps are fixed at 2026-11-06T12:00:00.000Z so the dump is the same on every run.

They were written by a Vitest script in the web app (`src/server/reference-fixtures.test.ts`, removed with the app when Beka became a CLI) and are now frozen: nothing regenerates them. `cargo test` checks the CLI against them (`src/fixtures.rs`, `src/convert/tests.rs`). If a deliberate change makes Beka disagree with one, edit the fixture by hand in the same pull request and explain why.

Everything here comes from `sample/`. Never add real household data.
