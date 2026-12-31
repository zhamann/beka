# Fixtures

What `beka` prints for the made-up household in `sample/`, checked by `src/fixtures.rs`, which lists the command behind each file. They began as reference results from the web app Beka replaced, so they're a second opinion on the arithmetic as well as a guard against accidental changes. If a deliberate change makes Beka disagree with one, edit the fixture in the same pull request and explain why.

`import-duplicates.csv` is an upload made from the household's own rows: exact duplicates of stored rows, one with another date format and description case, near misses (another description, account or amount), and a repeat within the file.

Everything here comes from `sample/`. Never add real household data.
