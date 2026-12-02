# Security

Beka holds a household's financial details, so security reports are welcome.

## Reporting a vulnerability

Report it privately through [GitHub's vulnerability reporting](https://github.com/zhamann/beka/security/advisories/new) rather than in a public issue. Include what you found, how to reproduce it, and which version or commit you tested. You'll get a reply within a week.

## Supported versions

Fixes go into the latest release. Upgrade by installing the newest binary.

## What Beka protects

Beka is a local program and a local SQLite file. There's no server, password, or network endpoint, and it makes no network connections. Anyone who can run programs as you, or read your files, can read the database, so its protection is your computer's own: your account, disk encryption, and file permissions. The same goes for its `backups/` folder.

Within that, these are in scope:

- `beka sql` must stay read-only: a query must not be able to change the database, attach another file, or run past its time limit.
- `beka convert` must never change the old database or the files beside it, and must never overwrite an existing file.
- `beka render` must write a page that loads nothing from the network and that can't run script from the household's data (for example, a merchant name in an imported CSV).
- Importing a crafted CSV must not do anything beyond adding transactions, or reach files other than the database.
- Output must not reveal data the command wasn't asked for, and `convert` reports counts only.

An agent that runs `beka` can read and change everything in the database; choose agents and model providers you trust with that.
