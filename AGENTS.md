# Beka

Beka is a self-hosted app that shows a household's current financial state: what each paycheck deposits, monthly spending by category, recurring payments, accounts and net worth, loans ranked by interest rate, and which credit card to use where. It doesn't plan or forecast; a separate AI agent answers questions using the data stored here. It must work well on phones, tablets, and desktops.

The app is built for any household that self-hosts it, so every optional detail (HSA, bonuses, employer match, …) stays optional.

## Stack

- Astro 7 with server rendering (`@astrojs/node`, standalone) and React 19 islands for interactive UI.
- shadcn/ui, `base-luma` style (Base UI primitives), Tabler icons, Tailwind CSS 4.
- Node 26 (see `.node-version`) runs the app; Bun (see `packageManager` in `package.json`) installs packages and runs scripts.

## Commands

- `bun dev`: start the dev server.
- `bun run build` / `bun run preview`: build and run the production server.
- `bun run verify`: every check CI runs (types, lint, format, tests). `bun install` turns on Git hooks that format and lint staged files on commit and run `verify` on push. `bun run lint` is the only use of Bun's canary, pinned in `tools/lint`, because `bun lint` isn't in a stable release yet. It's the only linter: don't add oxlint, ESLint or a lint plugin package.

## Code

- Follow what the lint rules say. Don't silence a rule. If one is wrong for this app, say so in the pull request.
- No comments, apart from a single-line `// WARNING:` for a hazard someone will step on again. Make the code explain itself with names, types and small functions. Reasons go in the pull request. `bun lint` can't read `.astro` files, so keep their frontmatter to imports, props and one call: a page calls its view in `src/views/` (`dashboardView(db, Astro.url)`), which returns what the template shows, and a component's logic sits beside it (`flow-layout.ts`). Views take `on` (today) so tests don't depend on the clock.
- Parse anything from outside or from storage (request bodies, MCP input, database rows, stored JSON, `sessionStorage`) with zod or a type guard instead of casting. Row schemas sit beside the queries in `src/server/`.
- Read settings only through `readConfig()` in `src/server/config.ts`.

## Tests

- Use the real implementation: a real SQLite database, the app's own operations. Use spies only to observe.
- Never read or write `process.env` in a test. Pass settings in instead: `handleRequest(config)` for the middleware, `chooseDataDir(dir)` for code that opens the shared database.
- Put tests beside their subject as `name.test.ts`, and use `it.each` for tables of cases. View tests load the made-up household with `sampleHousehold()` from `src/views/household.test-utils.ts`.

## UI conventions

- Build UI from shadcn components. Add them with `bunx shadcn@latest add <name>`.
- Never edit files in `src/components/ui/` or `src/hooks/use-mobile.ts`; they must stay updatable through the CLI, so lint and formatting skip them.
- App components compose shadcn components. Their own classes are limited to layout, spacing, and text size; no hand-built controls, menus, dialogs, or one-off colors.
- To style a link as a button, use `cn(buttonVariants({ ... }))`. `buttonVariants` alone doesn't resolve conflicting classes, so variants like `outline` lose their border.
- Theme changes belong in `src/styles/global.css` as tokens. Use theme tokens (`primary`, `muted-foreground`, …), never raw colors.
- Every screen must work at phone, tablet, and desktop widths.
- The look is Daylight: black ink on white sheets, with color kept for money. The chrome (page, sidebar, buttons, rules) is neutral; the only hues are the money streams (`income`, `recurring`, `spending`, `left-over`) each spending category's color (`category-1` to `category-8`, picked per category and named in `CATEGORY_COLORS`; use `categoryFill`), and the parts of a whole in a `Strip` (`chart-1` to `chart-4`). Don't give a hue any other job. Cards and tables are flat sheets (`bg-card`, hairline border, no shadow) laid on the page (`background`). Headings and big figures use `font-heading` (Gabarito); everything else the default sans (Figtree).
- The Dashboard leads with this month: spending so far against a usual month (`PaceChart`, from `spendingPace`), then each category against its average, then where a typical month goes as a flow (`Flow`: income sources → Income → Recurring, Spending, Left over).
- Elsewhere a page's answer is set as a sum with `Statement` (Assets − Debts = Net worth on Accounts), and `Strip` shows how a whole splits into parts, colored `chart-1` to `chart-4` in drawing order (never 1 beside 4, which color-blind readers can't tell apart). Totals sit under a heavy rule (`ledger-total`), subtotals under a light one (`ledger-subtotal`). Figures that aren't a sum are `Stat`s, unboxed, separated by a rule.
- Phones get a tab bar along the bottom (`MobileTabs`), with More opening the sidebar; tablets and desktops get the sidebar, which collapses to icons. Pages under another page get a back link from their `breadcrumb`.
- Show money with `formatMoney`, which writes negatives with a true minus sign. Money coming in (deposits, paychecks, income transactions) is `text-income`; money going out stays in the foreground color. Join details with commas, not middle dots.
- Text that carries information is at least `text-sm`; keep `text-xs` for code and incidental detail.
- The logo is `src/components/beka-mark.tsx`, mirrored in `public/favicon.svg`; keep them in sync.
- Forms live in a `FormDialog` (`src/components/form-dialog.tsx`) built from the field helpers in `src/components/form-fields.tsx`; destructive actions go through `ConfirmDelete`.
- In `.astro` files, shadcn's `render` prop doesn't work (Astro JSX isn't React). Put anything that needs it in a React component, like `LinkItem`.

## Data

- SQLite through Node's built-in `node:sqlite`, stored at `$DATA_DIR/beka.db` (default `./data`).
- Each domain has a module in `src/server/` that owns its reads and writes. The schema enforces the rules; modules translate violations into `BekaError`s with messages a person can read.
- Every change runs in a transaction and calls `logChange` so it shows up in the activity log. `runAs("agent", …)` marks changes the agent makes.
- Money is stored as integer cents. Dates are `YYYY-MM-DD` text.
- Schema changes are new numbered files in `src/server/migrations/`, applied in order at startup. Never edit a shipped migration.
- Mutations are operations in `src/actions/` (`op({ description, input, handler })`), validated with `astro/zod` and wrapped in `run`, which maps `BekaError`s to action errors. `src/actions/index.ts` turns each into an Astro Action for the app and lists them in `operations`, which the agent's MCP tools reuse, so every new operation needs a description written for an AI agent. After a successful mutation the client reloads, so pages always render from the database.
- Tests use Vitest against an in-memory database (`openDatabase(":memory:")`), or a temporary folder through `chooseDataDir` when the code under test opens the shared database.

## Paycheck calculator

- `src/lib/paycheck/` is a pure library (no database) that turns a job's settings into every paycheck of a year: federal withholding by the IRS percentage method for 2020-or-later Forms W-4, Social Security up to the wage base, Medicare with the additional 0.9%, state and local tax as a percent or flat amount, deductions with their tax treatment, and 401(k)/HSA limits with catch-up ages.
- Figures by tax year live in `tax-years.ts`. Add each new year from Publication 15-T and the IRS limit notices, copying the tables verbatim; tests check withholding against hand-worked examples.
- Paydays come from `schedule.ts`: weekend and Federal Reserve holiday paydays move to the previous (or next) business day.

## Transactions

- Amounts are cents with negative meaning money out. A category's type (`spending`, `income`, `excluded`) decides where its transactions count; `Uncategorized` is built in and counts as spending.
- Uploads go through `previewImport` (nothing saved) and then `importTransactions`. Duplicates are rows already stored with the same account, date, amount, and description; repeats inside one file are kept.
- `aiInstructions` (`src/server/import-instructions.ts`) builds the guide for the AI that prepares uploads from the current categories, accounts, and each merchant's category history.

## Recurring

- A recurring payment is one merchant charging on a schedule. Linking a transaction to it (`transactions.recurring_id`) is what flags it; its category doesn't change. `not_recurring` records charges someone unflagged so they aren't linked again.
- Imports call `linkRecurring` and then `suggestRecurring`, which saves `suggested` rows for people to confirm or dismiss. Detection takes every charge for bills that swing (one per period) and amount clusters otherwise, and passes `on` (today) so tests don't depend on the clock.
- Card annual fees are kept in step by `syncCardFee` whenever a card is saved.

## Agent access

- `/mcp` is a stateless MCP endpoint (JSON-RPC over HTTP POST) protected by agent keys from Settings; it skips the household password. Tools are in `src/server/agent/tools.ts`: read tools for computed views (overview, income, spending, recurring, debts, which card), a read-only `query_database` (run in its own process by `query.ts`, with an authorizer that allows only reads and a 5-second limit), `import_transactions_csv`, and every operation as a snake_case tool. Tools run inside `runAs("agent")`.

## Access

- Setting `BEKA_PASSWORD` makes every device sign in once (`src/middleware.ts`). The session cookie is derived from the password, so changing it signs everyone out.
- Without a password, the middleware answers only at hosts `isTrustedHost` accepts (private names, IP addresses, and `BEKA_HOSTS`), so another site can't reach the app through DNS rebinding.

## Git and pull requests

- All changes land through pull requests; never push to `main`.
- Branch names: `<type>/<short-description>`, e.g. `feat/spending-page`.
- PR titles and commit messages follow Conventional Commits (`feat:`, `fix:`, `chore:`, `build:`, `docs:`, `test:`, `refactor:`).
- PRs are squash-merged once CI passes.
- Each PR carries its own tests and README updates.
- Never commit real financial data. Personal seed files go in `local/`, which git ignores; `sample/` holds the made-up household for development and screenshots (POST `/dev/seed?file=sample/seed.json` to `bun dev`). Don't add Playwright as a dependency.
