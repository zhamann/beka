-- The made-up household from sample/ in the web app's schema, user_version 9. Regenerate with bun run fixtures.
PRAGMA user_version = 9;
PRAGMA foreign_keys = OFF;
BEGIN;
CREATE TABLE settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
) STRICT;
CREATE TABLE members (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE CHECK (length(trim(name)) > 0),
  -- Raises 401(k) and HSA limits at catch-up ages.
  birth_year INTEGER CHECK (birth_year BETWEEN 1900 AND 2100)
) STRICT;
INSERT INTO "members" VALUES (1, 'Alex', 1988);
INSERT INTO "members" VALUES (2, 'Sam', 1990);
CREATE TABLE activity (
  id INTEGER PRIMARY KEY,
  at TEXT NOT NULL,
  actor TEXT NOT NULL CHECK (actor IN ('app', 'agent')),
  action TEXT NOT NULL,
  entity TEXT NOT NULL,
  entity_id INTEGER,
  summary TEXT NOT NULL,
  before TEXT,
  after TEXT
) STRICT;
INSERT INTO "activity" VALUES (1, '2026-11-06T12:00:00.000Z', 'app', 'create', 'member', 1, 'Added Alex to the household', NULL, '{"id":1,"name":"Alex","birthYear":1988}');
INSERT INTO "activity" VALUES (2, '2026-11-06T12:00:00.000Z', 'app', 'create', 'member', 2, 'Added Sam to the household', NULL, '{"id":2,"name":"Sam","birthYear":1990}');
INSERT INTO "activity" VALUES (3, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 1, 'Added the account Joint Checking', NULL, '{"id":1,"name":"Joint Checking","kind":"checking","subtype":"","institution":"First Community Bank","last4":"1042","ownerId":null,"ownerName":null,"notes":"","archivedAt":null,"balance":{"id":1,"amount":624018,"asOf":"2026-11-01","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (4, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 2, 'Added the account High-Yield Savings', NULL, '{"id":2,"name":"High-Yield Savings","kind":"savings","subtype":"High-yield savings","institution":"Ally","last4":"8810","ownerId":null,"ownerName":null,"notes":"","archivedAt":null,"balance":{"id":2,"amount":1840000,"asOf":"2026-11-01","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (5, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 3, 'Added the account Alex''s 401(k)', NULL, '{"id":3,"name":"Alex''s 401(k)","kind":"retirement","subtype":"401(k)","institution":"Fidelity","last4":"","ownerId":1,"ownerName":"Alex","notes":"","archivedAt":null,"balance":{"id":3,"amount":8421055,"asOf":"2026-10-31","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (6, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 4, 'Added the account Sam''s Roth IRA', NULL, '{"id":4,"name":"Sam''s Roth IRA","kind":"retirement","subtype":"Roth IRA","institution":"Vanguard","last4":"","ownerId":2,"ownerName":"Sam","notes":"","archivedAt":null,"balance":{"id":4,"amount":3189002,"asOf":"2026-10-31","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (7, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 5, 'Added the account Sam''s HSA', NULL, '{"id":5,"name":"Sam''s HSA","kind":"hsa","subtype":"","institution":"HealthEquity","last4":"","ownerId":2,"ownerName":"Sam","notes":"","archivedAt":null,"balance":{"id":5,"amount":412066,"asOf":"2026-09-30","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (8, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 6, 'Added the account Home', NULL, '{"id":6,"name":"Home","kind":"asset","subtype":"Home","institution":"","last4":"","ownerId":null,"ownerName":null,"notes":"","archivedAt":null,"balance":{"id":6,"amount":36500000,"asOf":"2026-06-01","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (9, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 7, 'Added the account Subaru Outback', NULL, '{"id":7,"name":"Subaru Outback","kind":"asset","subtype":"Vehicle","institution":"","last4":"","ownerId":null,"ownerName":null,"notes":"","archivedAt":null,"balance":{"id":7,"amount":2150000,"asOf":"2026-06-01","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (10, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 8, 'Added the account Mortgage', NULL, '{"id":8,"name":"Mortgage","kind":"loan","subtype":"","institution":"Lakeview Loan Servicing","last4":"","ownerId":null,"ownerName":null,"notes":"","archivedAt":null,"balance":{"id":8,"amount":28741290,"asOf":"2026-11-01","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (11, '2026-11-06T12:00:00.000Z', 'app', 'create', 'loan', 8, 'Set the terms of Mortgage', NULL, '{"loanType":"mortgage","interestRate":0.06125,"minimumPayment":164518,"dueDay":1,"originalAmount":30400000,"escrow":51240}');
INSERT INTO "activity" VALUES (12, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 9, 'Added the account Car loan', NULL, '{"id":9,"name":"Car loan","kind":"loan","subtype":"","institution":"Northside Credit Union","last4":"","ownerId":null,"ownerName":null,"notes":"","archivedAt":null,"balance":{"id":9,"amount":982133,"asOf":"2026-11-01","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (13, '2026-11-06T12:00:00.000Z', 'app', 'create', 'loan', 9, 'Set the terms of Car loan', NULL, '{"loanType":"auto","interestRate":0.054900000000000004,"minimumPayment":41200,"dueDay":3,"originalAmount":2200000,"escrow":null}');
INSERT INTO "activity" VALUES (14, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 10, 'Added the account Sam''s student loan', NULL, '{"id":10,"name":"Sam''s student loan","kind":"loan","subtype":"","institution":"Nelnet","last4":"","ownerId":2,"ownerName":"Sam","notes":"","archivedAt":null,"balance":{"id":10,"amount":1438804,"asOf":"2026-10-15","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (15, '2026-11-06T12:00:00.000Z', 'app', 'create', 'loan', 10, 'Set the terms of Sam''s student loan', NULL, '{"loanType":"student","interestRate":0.068,"minimumPayment":26540,"dueDay":12,"originalAmount":3200000,"escrow":null}');
INSERT INTO "activity" VALUES (16, '2026-11-06T12:00:00.000Z', 'app', 'create', 'reward_category', 11, 'Added the reward category Costco', NULL, '{"id":11,"name":"Costco"}');
INSERT INTO "activity" VALUES (17, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 11, 'Added the account Everyday Visa', NULL, '{"id":11,"name":"Everyday Visa","kind":"credit_card","subtype":"","institution":"Chase","last4":"5521","ownerId":1,"ownerName":"Alex","notes":"","archivedAt":null,"balance":{"id":11,"amount":114022,"asOf":"2026-11-01","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (18, '2026-11-06T12:00:00.000Z', 'app', 'create', 'card', 11, 'Set the rewards and terms of Everyday Visa', NULL, '{"rewardsCurrency":"points","pointValue":1.25,"baseRate":1,"annualFee":9500,"annualFeeMonth":4,"foreignTransactionFee":false,"creditLimit":null,"apr":null,"statementDueDay":null,"carriesBalance":false,"bonuses":[{"rewardCategoryId":1,"rate":3,"cap":null,"capPeriod":null,"condition":"","year":null,"quarter":null},{"rewardCategoryId":7,"rate":3,"cap":null,"capPeriod":null,"condition":"Online groceries only","year":null,"quarter":null},{"rewardCategoryId":5,"rate":3,"cap":null,"capPeriod":null,"condition":"","year":null,"quarter":null},{"rewardCategoryId":4,"rate":2,"cap":null,"capPeriod":null,"condition":"","year":null,"quarter":null}],"credits":[{"name":"Hotel credit","annualValue":5000}]}');
INSERT INTO "activity" VALUES (19, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 12, 'Added the account Grocery Cash Card', NULL, '{"id":12,"name":"Grocery Cash Card","kind":"credit_card","subtype":"","institution":"American Express","last4":"3007","ownerId":2,"ownerName":"Sam","notes":"","archivedAt":null,"balance":{"id":12,"amount":40215,"asOf":"2026-11-01","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (20, '2026-11-06T12:00:00.000Z', 'app', 'create', 'card', 12, 'Set the rewards and terms of Grocery Cash Card', NULL, '{"rewardsCurrency":"cash","pointValue":1,"baseRate":1,"annualFee":9500,"annualFeeMonth":9,"foreignTransactionFee":true,"creditLimit":null,"apr":null,"statementDueDay":null,"carriesBalance":false,"bonuses":[{"rewardCategoryId":2,"rate":6,"cap":600000,"capPeriod":"year","condition":"","year":null,"quarter":null},{"rewardCategoryId":5,"rate":6,"cap":null,"capPeriod":null,"condition":"","year":null,"quarter":null},{"rewardCategoryId":3,"rate":3,"cap":null,"capPeriod":null,"condition":"","year":null,"quarter":null},{"rewardCategoryId":8,"rate":3,"cap":null,"capPeriod":null,"condition":"","year":null,"quarter":null}],"credits":[]}');
INSERT INTO "activity" VALUES (21, '2026-11-06T12:00:00.000Z', 'app', 'create', 'account', 13, 'Added the account Flat 2% Card', NULL, '{"id":13,"name":"Flat 2% Card","kind":"credit_card","subtype":"","institution":"Citi","last4":"7719","ownerId":null,"ownerName":null,"notes":"","archivedAt":null,"balance":{"id":13,"amount":0,"asOf":"2026-11-01","recordedAt":"2026-11-06T12:00:00.000Z"}}');
INSERT INTO "activity" VALUES (22, '2026-11-06T12:00:00.000Z', 'app', 'create', 'card', 13, 'Set the rewards and terms of Flat 2% Card', NULL, '{"rewardsCurrency":"cash","pointValue":1,"baseRate":2,"annualFee":0,"annualFeeMonth":null,"foreignTransactionFee":true,"creditLimit":null,"apr":0.24489999999999998,"statementDueDay":null,"carriesBalance":false,"bonuses":[],"credits":[]}');
INSERT INTO "activity" VALUES (23, '2026-11-06T12:00:00.000Z', 'app', 'create', 'job', 1, 'Added Alex''s job at Brightline Logistics', NULL, '{"memberId":1,"employer":"Brightline Logistics","pay":{"type":"salary","annual":8800000},"schedule":{"kind":"semimonthly","days":[15,31]},"businessDayRule":"previous","w4":{"filingStatus":"married_jointly","multipleJobs":true,"dependentsAmount":220000,"otherIncome":0,"deductions":0,"extraWithholding":0},"stateTax":{"mode":"percent","value":4.25,"bonusPercent":null},"localTax":null,"deductions":[{"mode":"percent","value":8,"name":"401(k)","type":"traditional_401k","treatment":"pretax_income","appliesToBonus":true,"hsaCoverage":"self"},{"mode":"amount","value":18500,"name":"Medical","type":"medical","treatment":"pretax_all","appliesToBonus":false,"hsaCoverage":"self"},{"mode":"amount","value":1450,"name":"Dental","type":"dental","treatment":"pretax_all","appliesToBonus":false,"hsaCoverage":"self"},{"mode":"amount","value":625,"name":"Life insurance","type":"life_insurance","treatment":"posttax","appliesToBonus":false,"hsaCoverage":"self"}],"employerContributions":[{"mode":"percent","value":4,"name":"401(k) match","type":"retirement_match"}],"bonus":{"mode":"percent","value":5,"schedule":{"kind":"yearly","month":3,"day":15},"withPaycheck":false},"depositAccountId":1,"splits":[{"mode":"amount","value":15000,"accountId":2}]}');
INSERT INTO "activity" VALUES (24, '2026-11-06T12:00:00.000Z', 'app', 'create', 'job', 2, 'Added Sam''s job at Riverside Clinic', NULL, '{"memberId":2,"employer":"Riverside Clinic","pay":{"type":"hourly","rate":3150,"hoursPerPeriod":72,"overtimeHours":4},"schedule":{"kind":"biweekly","anchor":"2026-10-30"},"businessDayRule":"previous","w4":{"filingStatus":"married_jointly","multipleJobs":true,"dependentsAmount":220000,"otherIncome":0,"deductions":0,"extraWithholding":0},"stateTax":{"mode":"percent","value":4.25,"bonusPercent":null},"localTax":null,"deductions":[{"mode":"amount","value":12000,"name":"HSA","type":"hsa","treatment":"pretax_all","appliesToBonus":false,"hsaCoverage":"family"},{"mode":"percent","value":5,"name":"Roth 403(b)","type":"roth_401k","treatment":"posttax","appliesToBonus":false,"hsaCoverage":"self"}],"employerContributions":[{"mode":"amount","value":2000,"name":"Employer HSA","type":"hsa"}],"bonus":null,"depositAccountId":1,"splits":[]}');
INSERT INTO "activity" VALUES (25, '2026-11-06T12:00:00.000Z', 'app', 'create', 'other_income', 1, 'Added Alex''s Rental income', NULL, '{"id":1,"memberId":1,"memberName":"Alex","name":"Rental income","amount":95000,"schedule":{"kind":"monthly","day":1},"businessDayRule":"next","taxable":true,"accountId":1}');
INSERT INTO "activity" VALUES (26, '2026-11-06T12:00:00.000Z', 'app', 'import', 'import', 1, 'Imported 534 transactions from seed', NULL, '{"added":534,"skipped":0,"fileName":"seed"}');
INSERT INTO "activity" VALUES (27, '2026-11-06T12:00:00.000Z', 'app', 'update', 'recurring', 7, 'Confirmed City Power & Light as recurring', '{"status":"suggested"}', '{"status":"active"}');
INSERT INTO "activity" VALUES (28, '2026-11-06T12:00:00.000Z', 'app', 'update', 'recurring', 10, 'Confirmed Fiberlink Internet as recurring', '{"status":"suggested"}', '{"status":"active"}');
INSERT INTO "activity" VALUES (29, '2026-11-06T12:00:00.000Z', 'app', 'update', 'recurring', 3, 'Confirmed Lakeview Mortgage as recurring', '{"status":"suggested"}', '{"status":"active"}');
INSERT INTO "activity" VALUES (30, '2026-11-06T12:00:00.000Z', 'app', 'update', 'recurring', 9, 'Confirmed Metro Water as recurring', '{"status":"suggested"}', '{"status":"active"}');
INSERT INTO "activity" VALUES (31, '2026-11-06T12:00:00.000Z', 'app', 'update', 'recurring', 8, 'Confirmed Nelnet as recurring', '{"status":"suggested"}', '{"status":"active"}');
INSERT INTO "activity" VALUES (32, '2026-11-06T12:00:00.000Z', 'app', 'update', 'recurring', 6, 'Confirmed Netflix as recurring', '{"status":"suggested"}', '{"status":"active"}');
INSERT INTO "activity" VALUES (33, '2026-11-06T12:00:00.000Z', 'app', 'update', 'recurring', 5, 'Confirmed Northside Credit Union as recurring', '{"status":"suggested"}', '{"status":"active"}');
INSERT INTO "activity" VALUES (34, '2026-11-06T12:00:00.000Z', 'app', 'update', 'recurring', 4, 'Confirmed Planet Fitness as recurring', '{"status":"suggested"}', '{"status":"active"}');
INSERT INTO "activity" VALUES (35, '2026-11-06T12:00:00.000Z', 'app', 'update', 'recurring', 11, 'Confirmed State Farm as recurring', '{"status":"suggested"}', '{"status":"active"}');
INSERT INTO "activity" VALUES (36, '2026-11-06T12:00:00.000Z', 'app', 'update', 'transaction', 206, 'Marked Amazon Prime on Mar 3, 2026 as recurring', '{"recurringId":null}', '{"recurringId":13}');
INSERT INTO "activity" VALUES (37, '2026-11-06T12:00:00.000Z', 'app', 'create', 'recurring', 14, 'Added the recurring payment Car registration', NULL, '{"name":"Car registration","merchant":"","frequency":"yearly","amountMode":"latest","matchMode":"any","manualAmount":14800,"anchorDate":"2027-03-15","categoryId":1,"accountId":null}');
CREATE TABLE accounts (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE CHECK (length(trim(name)) > 0),
  kind TEXT NOT NULL CHECK (
    kind IN ('checking', 'savings', 'brokerage', 'retirement', 'hsa', 'asset', 'loan', 'credit_card')
  ),
  -- A finer description, like "Roth IRA", "Home", or "Vehicle".
  subtype TEXT NOT NULL DEFAULT '',
  institution TEXT NOT NULL DEFAULT '',
  last4 TEXT NOT NULL DEFAULT '' CHECK (last4 = '' OR (length(last4) = 4 AND last4 NOT GLOB '*[^0-9]*')),
  -- No owner means the account is joint.
  owner_id INTEGER REFERENCES members (id) ON DELETE RESTRICT,
  notes TEXT NOT NULL DEFAULT '',
  -- Closed accounts and paid-off loans are archived, not deleted.
  archived_at TEXT
) STRICT;
INSERT INTO "accounts" VALUES (1, 'Joint Checking', 'checking', '', 'First Community Bank', '1042', NULL, '', NULL);
INSERT INTO "accounts" VALUES (2, 'High-Yield Savings', 'savings', 'High-yield savings', 'Ally', '8810', NULL, '', NULL);
INSERT INTO "accounts" VALUES (3, 'Alex''s 401(k)', 'retirement', '401(k)', 'Fidelity', '', 1, '', NULL);
INSERT INTO "accounts" VALUES (4, 'Sam''s Roth IRA', 'retirement', 'Roth IRA', 'Vanguard', '', 2, '', NULL);
INSERT INTO "accounts" VALUES (5, 'Sam''s HSA', 'hsa', '', 'HealthEquity', '', 2, '', NULL);
INSERT INTO "accounts" VALUES (6, 'Home', 'asset', 'Home', '', '', NULL, '', NULL);
INSERT INTO "accounts" VALUES (7, 'Subaru Outback', 'asset', 'Vehicle', '', '', NULL, '', NULL);
INSERT INTO "accounts" VALUES (8, 'Mortgage', 'loan', '', 'Lakeview Loan Servicing', '', NULL, '', NULL);
INSERT INTO "accounts" VALUES (9, 'Car loan', 'loan', '', 'Northside Credit Union', '', NULL, '', NULL);
INSERT INTO "accounts" VALUES (10, 'Sam''s student loan', 'loan', '', 'Nelnet', '', 2, '', NULL);
INSERT INTO "accounts" VALUES (11, 'Everyday Visa', 'credit_card', '', 'Chase', '5521', 1, '', NULL);
INSERT INTO "accounts" VALUES (12, 'Grocery Cash Card', 'credit_card', '', 'American Express', '3007', 2, '', NULL);
INSERT INTO "accounts" VALUES (13, 'Flat 2% Card', 'credit_card', '', 'Citi', '7719', NULL, '', NULL);
CREATE TABLE balances (
  id INTEGER PRIMARY KEY,
  account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
  amount INTEGER NOT NULL,
  as_of TEXT NOT NULL,
  recorded_at TEXT NOT NULL
) STRICT;
INSERT INTO "balances" VALUES (1, 1, 624018, '2026-11-01', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (2, 2, 1840000, '2026-11-01', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (3, 3, 8421055, '2026-10-31', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (4, 4, 3189002, '2026-10-31', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (5, 5, 412066, '2026-09-30', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (6, 6, 36500000, '2026-06-01', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (7, 7, 2150000, '2026-06-01', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (8, 8, 28741290, '2026-11-01', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (9, 9, 982133, '2026-11-01', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (10, 10, 1438804, '2026-10-15', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (11, 11, 114022, '2026-11-01', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (12, 12, 40215, '2026-11-01', '2026-11-06T12:00:00.000Z');
INSERT INTO "balances" VALUES (13, 13, 0, '2026-11-01', '2026-11-06T12:00:00.000Z');
CREATE TABLE loans (
  account_id INTEGER PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
  loan_type TEXT NOT NULL CHECK (loan_type IN ('mortgage', 'auto', 'student', 'personal', 'other')),
  -- A yearly rate as a fraction, like 0.0924 for 9.24%.
  interest_rate REAL NOT NULL CHECK (interest_rate >= 0 AND interest_rate < 1),
  minimum_payment INTEGER NOT NULL CHECK (minimum_payment >= 0),
  due_day INTEGER CHECK (due_day BETWEEN 1 AND 31),
  original_amount INTEGER CHECK (original_amount >= 0),
  -- The part of a mortgage payment that goes to taxes and insurance.
  escrow INTEGER CHECK (escrow >= 0)
) STRICT;
INSERT INTO "loans" VALUES (8, 'mortgage', 0.06125, 164518, 1, 30400000, 51240);
INSERT INTO "loans" VALUES (9, 'auto', 0.054900000000000004, 41200, 3, 2200000, NULL);
INSERT INTO "loans" VALUES (10, 'student', 0.068, 26540, 12, 3200000, NULL);
CREATE TABLE reward_categories (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE CHECK (length(trim(name)) > 0)
) STRICT;
INSERT INTO "reward_categories" VALUES (1, 'Dining');
INSERT INTO "reward_categories" VALUES (2, 'Groceries');
INSERT INTO "reward_categories" VALUES (3, 'Gas');
INSERT INTO "reward_categories" VALUES (4, 'Travel');
INSERT INTO "reward_categories" VALUES (5, 'Streaming');
INSERT INTO "reward_categories" VALUES (6, 'Drugstores');
INSERT INTO "reward_categories" VALUES (7, 'Online shopping');
INSERT INTO "reward_categories" VALUES (8, 'Transit');
INSERT INTO "reward_categories" VALUES (9, 'Entertainment');
INSERT INTO "reward_categories" VALUES (10, 'Home improvement');
INSERT INTO "reward_categories" VALUES (11, 'Costco');
CREATE TABLE cards (
  account_id INTEGER PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
  rewards_currency TEXT NOT NULL CHECK (rewards_currency IN ('cash', 'points', 'miles')),
  -- Cents each point or mile is worth; cash back is always 1.
  point_value REAL NOT NULL CHECK (point_value > 0),
  -- Rewards per dollar on everything else: 1.5 is 1.5% cash back or 1.5 points.
  base_rate REAL NOT NULL CHECK (base_rate >= 0),
  annual_fee INTEGER NOT NULL DEFAULT 0 CHECK (annual_fee >= 0),
  -- The month the annual fee posts, 1–12.
  annual_fee_month INTEGER CHECK (annual_fee_month BETWEEN 1 AND 12),
  foreign_transaction_fee INTEGER NOT NULL DEFAULT 0 CHECK (foreign_transaction_fee IN (0, 1)),
  credit_limit INTEGER CHECK (credit_limit >= 0),
  -- A yearly rate as a fraction.
  apr REAL CHECK (apr >= 0 AND apr < 1),
  statement_due_day INTEGER CHECK (statement_due_day BETWEEN 1 AND 31),
  -- Carrying a balance month to month puts the card in the loan ranking.
  carries_balance INTEGER NOT NULL DEFAULT 0 CHECK (carries_balance IN (0, 1))
) STRICT;
INSERT INTO "cards" VALUES (11, 'points', 1.25, 1.0, 9500, 4, 0, NULL, NULL, NULL, 0);
INSERT INTO "cards" VALUES (12, 'cash', 1.0, 1.0, 9500, 9, 1, NULL, NULL, NULL, 0);
INSERT INTO "cards" VALUES (13, 'cash', 1.0, 2.0, 0, NULL, 1, NULL, 0.24489999999999998, NULL, 0);
CREATE TABLE card_bonuses (
  id INTEGER PRIMARY KEY,
  card_id INTEGER NOT NULL REFERENCES cards (account_id) ON DELETE CASCADE,
  reward_category_id INTEGER NOT NULL REFERENCES reward_categories (id) ON DELETE RESTRICT,
  rate REAL NOT NULL CHECK (rate >= 0),
  -- Spending the bonus applies to per period, in cents; above it the base rate applies.
  cap INTEGER CHECK (cap > 0),
  cap_period TEXT CHECK (cap_period IN ('month', 'quarter', 'year')),
  condition TEXT NOT NULL DEFAULT '',
  year INTEGER CHECK (year BETWEEN 2000 AND 2100),
  quarter INTEGER CHECK (quarter BETWEEN 1 AND 4),
  CHECK ((cap IS NULL) = (cap_period IS NULL)),
  CHECK ((year IS NULL) = (quarter IS NULL))
) STRICT;
INSERT INTO "card_bonuses" VALUES (1, 11, 1, 3.0, NULL, NULL, '', NULL, NULL);
INSERT INTO "card_bonuses" VALUES (2, 11, 4, 2.0, NULL, NULL, '', NULL, NULL);
INSERT INTO "card_bonuses" VALUES (3, 11, 5, 3.0, NULL, NULL, '', NULL, NULL);
INSERT INTO "card_bonuses" VALUES (4, 11, 7, 3.0, NULL, NULL, 'Online groceries only', NULL, NULL);
INSERT INTO "card_bonuses" VALUES (5, 12, 2, 6.0, 600000, 'year', '', NULL, NULL);
INSERT INTO "card_bonuses" VALUES (6, 12, 5, 6.0, NULL, NULL, '', NULL, NULL);
INSERT INTO "card_bonuses" VALUES (7, 12, 3, 3.0, NULL, NULL, '', NULL, NULL);
INSERT INTO "card_bonuses" VALUES (8, 12, 8, 3.0, NULL, NULL, '', NULL, NULL);
CREATE TABLE card_credits (
  id INTEGER PRIMARY KEY,
  card_id INTEGER NOT NULL REFERENCES cards (account_id) ON DELETE CASCADE,
  name TEXT NOT NULL CHECK (length(trim(name)) > 0),
  annual_value INTEGER NOT NULL CHECK (annual_value >= 0)
) STRICT;
INSERT INTO "card_credits" VALUES (1, 11, 'Hotel credit', 5000);
CREATE TABLE jobs (
  id INTEGER PRIMARY KEY,
  member_id INTEGER NOT NULL REFERENCES members (id) ON DELETE RESTRICT,
  employer TEXT NOT NULL CHECK (length(trim(employer)) > 0),
  -- {"type":"salary","annual":…} or {"type":"hourly","rate":…,"hoursPerPeriod":…,"overtimeHours":…}
  pay TEXT NOT NULL,
  schedule TEXT NOT NULL,
  business_day_rule TEXT NOT NULL CHECK (business_day_rule IN ('previous', 'next', 'none')),
  w4 TEXT NOT NULL,
  state_tax TEXT,
  local_tax TEXT,
  deductions TEXT NOT NULL DEFAULT '[]',
  employer_contributions TEXT NOT NULL DEFAULT '[]',
  bonus TEXT,
  -- Where the paycheck lands, after any splits.
  deposit_account_id INTEGER REFERENCES accounts (id) ON DELETE RESTRICT
) STRICT;
INSERT INTO "jobs" VALUES (1, 1, 'Brightline Logistics', '{"type":"salary","annual":8800000}', '{"kind":"semimonthly","days":[15,31]}', 'previous', '{"filingStatus":"married_jointly","multipleJobs":true,"dependentsAmount":220000,"otherIncome":0,"deductions":0,"extraWithholding":0}', '{"mode":"percent","value":4.25,"bonusPercent":null}', NULL, '[{"mode":"percent","value":8,"name":"401(k)","type":"traditional_401k","treatment":"pretax_income","appliesToBonus":true,"hsaCoverage":"self"},{"mode":"amount","value":18500,"name":"Medical","type":"medical","treatment":"pretax_all","appliesToBonus":false,"hsaCoverage":"self"},{"mode":"amount","value":1450,"name":"Dental","type":"dental","treatment":"pretax_all","appliesToBonus":false,"hsaCoverage":"self"},{"mode":"amount","value":625,"name":"Life insurance","type":"life_insurance","treatment":"posttax","appliesToBonus":false,"hsaCoverage":"self"}]', '[{"mode":"percent","value":4,"name":"401(k) match","type":"retirement_match"}]', '{"mode":"percent","value":5,"schedule":{"kind":"yearly","month":3,"day":15},"withPaycheck":false}', 1);
INSERT INTO "jobs" VALUES (2, 2, 'Riverside Clinic', '{"type":"hourly","rate":3150,"hoursPerPeriod":72,"overtimeHours":4}', '{"kind":"biweekly","anchor":"2026-10-30"}', 'previous', '{"filingStatus":"married_jointly","multipleJobs":true,"dependentsAmount":220000,"otherIncome":0,"deductions":0,"extraWithholding":0}', '{"mode":"percent","value":4.25,"bonusPercent":null}', NULL, '[{"mode":"amount","value":12000,"name":"HSA","type":"hsa","treatment":"pretax_all","appliesToBonus":false,"hsaCoverage":"family"},{"mode":"percent","value":5,"name":"Roth 403(b)","type":"roth_401k","treatment":"posttax","appliesToBonus":false,"hsaCoverage":"self"}]', '[{"mode":"amount","value":2000,"name":"Employer HSA","type":"hsa"}]', NULL, 1);
CREATE TABLE job_splits (
  id INTEGER PRIMARY KEY,
  job_id INTEGER NOT NULL REFERENCES jobs (id) ON DELETE CASCADE,
  position INTEGER NOT NULL,
  account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE RESTRICT,
  mode TEXT NOT NULL CHECK (mode IN ('percent', 'amount')),
  value REAL NOT NULL CHECK (value > 0)
) STRICT;
INSERT INTO "job_splits" VALUES (1, 1, 0, 2, 'amount', 15000.0);
CREATE TABLE other_income (
  id INTEGER PRIMARY KEY,
  member_id INTEGER NOT NULL REFERENCES members (id) ON DELETE RESTRICT,
  name TEXT NOT NULL CHECK (length(trim(name)) > 0),
  amount INTEGER NOT NULL CHECK (amount > 0),
  schedule TEXT NOT NULL,
  business_day_rule TEXT NOT NULL CHECK (business_day_rule IN ('previous', 'next', 'none')),
  taxable INTEGER NOT NULL CHECK (taxable IN (0, 1)),
  account_id INTEGER REFERENCES accounts (id) ON DELETE RESTRICT
) STRICT;
INSERT INTO "other_income" VALUES (1, 1, 'Rental income', 95000, '{"kind":"monthly","day":1}', 'next', 1, 1);
CREATE TABLE categories (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE CHECK (length(trim(name)) > 0),
  type TEXT NOT NULL CHECK (type IN ('spending', 'income', 'excluded')),
  hidden INTEGER NOT NULL DEFAULT 0 CHECK (hidden IN (0, 1)),
  -- Built-in categories (Uncategorized) can't be renamed or deleted.
  builtin INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1))
, color INTEGER NOT NULL DEFAULT 1 CHECK (color BETWEEN 1 AND 8)) STRICT;
INSERT INTO "categories" VALUES (1, 'Auto & Transport', 'spending', 0, 0, 1);
INSERT INTO "categories" VALUES (2, 'Bills & Utilities', 'spending', 0, 0, 4);
INSERT INTO "categories" VALUES (3, 'Business', 'spending', 0, 0, 1);
INSERT INTO "categories" VALUES (4, 'Cash & Checks', 'spending', 0, 0, 2);
INSERT INTO "categories" VALUES (5, 'Charitable Donations', 'spending', 0, 0, 3);
INSERT INTO "categories" VALUES (6, 'Credit Card Payment', 'excluded', 0, 0, 1);
INSERT INTO "categories" VALUES (7, 'Dining & Drinks', 'spending', 0, 0, 2);
INSERT INTO "categories" VALUES (8, 'Education', 'spending', 0, 0, 4);
INSERT INTO "categories" VALUES (9, 'Entertainment & Rec.', 'spending', 0, 0, 5);
INSERT INTO "categories" VALUES (10, 'Family Care', 'spending', 0, 0, 6);
INSERT INTO "categories" VALUES (11, 'Fees', 'spending', 0, 0, 7);
INSERT INTO "categories" VALUES (12, 'Gifts', 'spending', 0, 0, 8);
INSERT INTO "categories" VALUES (13, 'Groceries', 'spending', 0, 0, 3);
INSERT INTO "categories" VALUES (14, 'Health & Wellness', 'spending', 0, 0, 8);
INSERT INTO "categories" VALUES (15, 'Home & Garden', 'spending', 0, 0, 6);
INSERT INTO "categories" VALUES (16, 'Ignore', 'excluded', 0, 0, 2);
INSERT INTO "categories" VALUES (17, 'Income', 'income', 0, 0, 3);
INSERT INTO "categories" VALUES (18, 'Internal Transfers', 'excluded', 0, 0, 4);
INSERT INTO "categories" VALUES (19, 'Investment', 'excluded', 0, 0, 5);
INSERT INTO "categories" VALUES (20, 'Legal', 'spending', 0, 0, 1);
INSERT INTO "categories" VALUES (21, 'Loan Payment', 'spending', 0, 0, 2);
INSERT INTO "categories" VALUES (22, 'Medical', 'spending', 0, 0, 3);
INSERT INTO "categories" VALUES (23, 'Personal Care', 'spending', 0, 0, 4);
INSERT INTO "categories" VALUES (24, 'Pets', 'spending', 0, 0, 5);
INSERT INTO "categories" VALUES (25, 'Reimbursement', 'excluded', 0, 0, 6);
INSERT INTO "categories" VALUES (26, 'Savings Transfer', 'excluded', 0, 0, 7);
INSERT INTO "categories" VALUES (27, 'Shopping', 'spending', 0, 0, 5);
INSERT INTO "categories" VALUES (28, 'Software & Tech', 'spending', 0, 0, 6);
INSERT INTO "categories" VALUES (29, 'Taxes', 'spending', 0, 0, 7);
INSERT INTO "categories" VALUES (30, 'Travel & Vacation', 'spending', 0, 0, 7);
INSERT INTO "categories" VALUES (31, 'Uncategorized', 'spending', 0, 1, 8);
CREATE TABLE imports (
  id INTEGER PRIMARY KEY,
  imported_at TEXT NOT NULL,
  actor TEXT NOT NULL CHECK (actor IN ('app', 'agent')),
  file_name TEXT NOT NULL DEFAULT '',
  added INTEGER NOT NULL,
  skipped INTEGER NOT NULL
) STRICT;
INSERT INTO "imports" VALUES (1, '2026-11-06T12:00:00.000Z', 'app', 'seed', 534, 0);
CREATE TABLE transactions (
  id INTEGER PRIMARY KEY,
  date TEXT NOT NULL,
  account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE RESTRICT,
  -- A clean name like "Walmart" that groups a merchant's transactions.
  merchant TEXT NOT NULL CHECK (length(trim(merchant)) > 0),
  -- The original text from the bank.
  description TEXT NOT NULL,
  -- Cents: negative is money out, positive is money in.
  amount INTEGER NOT NULL,
  category_id INTEGER NOT NULL REFERENCES categories (id) ON DELETE RESTRICT,
  notes TEXT NOT NULL DEFAULT '',
  -- Undoing an import deletes its transactions.
  import_id INTEGER REFERENCES imports (id) ON DELETE CASCADE
, recurring_id INTEGER REFERENCES recurring (id) ON DELETE SET NULL, not_recurring INTEGER NOT NULL DEFAULT 0 CHECK (not_recurring IN (0, 1))) STRICT;
INSERT INTO "transactions" VALUES (1, '2025-10-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (2, '2025-10-01', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (3, '2025-10-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (4, '2025-10-02', 11, 'Home Depot', 'THE HOME DEPOT #2201', -22432, 15, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (5, '2025-10-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (6, '2025-10-03', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (7, '2025-10-04', 11, 'Amazon', 'AMAZON', -2659, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (8, '2025-10-05', 12, 'Kroger', 'KROGER #0412', -12706, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (9, '2025-10-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (10, '2025-10-07', 11, 'Costco', 'COSTCO WHSE #1187', -12188, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (11, '2025-10-07', 11, 'Pizza Palace', 'PIZZA PALACE', -5039, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (12, '2025-10-07', 11, 'Target', 'TARGET', -13465, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (13, '2025-10-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -18772, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (14, '2025-10-09', 11, 'Pizza Palace', 'PIZZA PALACE', -5618, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (15, '2025-10-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (16, '2025-10-14', 1, 'Metro Water', 'METRO WATER DEPT', -3858, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (17, '2025-10-14', 12, 'Kroger', 'KROGER #0412', -3897, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (18, '2025-10-14', 11, 'Pizza Palace', 'PIZZA PALACE', -1967, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (19, '2025-10-15', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (20, '2025-10-15', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (21, '2025-10-17', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (22, '2025-10-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (23, '2025-10-18', 12, 'Kroger', 'KROGER #0412', -4587, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (24, '2025-10-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (25, '2025-10-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (26, '2025-10-22', 12, 'Kroger', 'KROGER #0412', -12758, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (27, '2025-10-23', 11, 'Shell', 'SHELL OIL 5741', -4426, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (28, '2025-10-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (29, '2025-10-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (30, '2025-10-25', 11, 'Shell', 'SHELL OIL 5741', -5537, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (31, '2025-10-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (32, '2025-10-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (33, '2025-10-28', 2, 'Interest', 'INTEREST PAID', 3020, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (34, '2025-10-28', 11, 'Petco', 'PETCO 1290', -4736, 24, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (35, '2025-10-31', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (36, '2025-10-31', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (37, '2025-10-31', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (38, '2025-11-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (39, '2025-11-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (40, '2025-11-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (41, '2025-11-03', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (42, '2025-11-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (43, '2025-11-08', 11, 'Shell', 'SHELL OIL 5741', -5185, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (44, '2025-11-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -17275, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (45, '2025-11-09', 11, 'Petco', 'PETCO 1290', -2930, 24, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (46, '2025-11-10', 12, 'Kroger', 'KROGER #0412', -13868, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (47, '2025-11-10', 12, 'Kroger', 'KROGER #0412', -15815, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (48, '2025-11-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (49, '2025-11-12', 12, 'Kroger', 'KROGER #0412', -10717, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (50, '2025-11-12', 11, 'Panera Bread', 'PANERA BREAD', -2803, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (51, '2025-11-13', 11, 'Shell', 'SHELL OIL 5741', -3983, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (52, '2025-11-14', 1, 'Metro Water', 'METRO WATER DEPT', -6038, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (53, '2025-11-14', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (54, '2025-11-14', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (55, '2025-11-14', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (56, '2025-11-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (57, '2025-11-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (58, '2025-11-20', 12, 'Kroger', 'KROGER #0412', -14568, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (59, '2025-11-20', 11, 'Chipotle', 'CHIPOTLE', -4537, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (60, '2025-11-21', 11, 'Local Taco', 'LOCAL TACO', -5771, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (61, '2025-11-21', 11, 'Shell', 'SHELL OIL 5741', -5196, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (62, '2025-11-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (63, '2025-11-22', 12, 'Kroger', 'KROGER #0412', -6349, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (64, '2025-11-23', 12, 'Kroger', 'KROGER #0412', -4369, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (65, '2025-11-23', 11, 'Starbucks', 'STARBUCKS', -6407, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (66, '2025-11-24', 11, 'Pizza Palace', 'PIZZA PALACE', -2118, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (67, '2025-11-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (68, '2025-11-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (69, '2025-11-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (70, '2025-11-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (71, '2025-11-27', 11, 'Target', 'TARGET', -1901, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (72, '2025-11-28', 2, 'Interest', 'INTEREST PAID', 3103, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (73, '2025-11-28', 11, 'Costco', 'COSTCO WHSE #1187', -9818, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (74, '2025-11-28', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (75, '2025-11-28', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (76, '2025-11-28', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (77, '2025-12-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (78, '2025-12-01', 11, 'Shell', 'SHELL OIL 5741', -5173, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (79, '2025-12-01', 11, 'Amazon', 'AMAZON', -13423, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (80, '2025-12-01', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (81, '2025-12-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (82, '2025-12-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (83, '2025-12-03', 11, 'Pizza Palace', 'PIZZA PALACE', -2986, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (84, '2025-12-04', 11, 'Shell', 'SHELL OIL 5741', -5177, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (85, '2025-12-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (86, '2025-12-08', 11, 'Costco', 'COSTCO WHSE #1187', -25952, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (87, '2025-12-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -17724, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (88, '2025-12-09', 12, 'Kroger', 'KROGER #0412', -5245, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (89, '2025-12-09', 12, 'Kroger', 'KROGER #0412', -12838, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (90, '2025-12-10', 11, 'Target', 'TARGET', -6935, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (91, '2025-12-10', 11, 'Amazon', 'AMAZON MKTPLACE', -23891, 12, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (92, '2025-12-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (93, '2025-12-12', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (94, '2025-12-13', 12, 'Kroger', 'KROGER #0412', -14559, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (95, '2025-12-14', 1, 'Metro Water', 'METRO WATER DEPT', -5451, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (96, '2025-12-15', 11, 'Shell', 'SHELL OIL 5741', -4734, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (97, '2025-12-15', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (98, '2025-12-15', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (99, '2025-12-16', 11, 'Pizza Palace', 'PIZZA PALACE', -1164, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (100, '2025-12-17', 11, 'Home Depot', 'THE HOME DEPOT #2201', -23335, 15, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (101, '2025-12-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (102, '2025-12-18', 11, 'Shell', 'SHELL OIL 5741', -5696, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (103, '2025-12-19', 11, 'Costco', 'COSTCO WHSE #1187', -15189, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (104, '2025-12-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (105, '2025-12-21', 12, 'Kroger', 'KROGER #0412', -9236, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (106, '2025-12-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (107, '2025-12-24', 12, 'Kroger', 'KROGER #0412', -10517, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (108, '2025-12-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (109, '2025-12-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (110, '2025-12-25', 11, 'Amazon', 'AMAZON', -9512, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (111, '2025-12-26', 11, 'Panera Bread', 'PANERA BREAD', -4819, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (112, '2025-12-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (113, '2025-12-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (114, '2025-12-26', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (115, '2025-12-28', 2, 'Interest', 'INTEREST PAID', 2970, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (116, '2025-12-28', 11, 'Chipotle', 'CHIPOTLE', -1280, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (117, '2025-12-31', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (118, '2025-12-31', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (119, '2026-01-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (120, '2026-01-01', 12, 'Kroger', 'KROGER #0412', -10987, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (121, '2026-01-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (122, '2026-01-02', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (123, '2026-01-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (124, '2026-01-05', 12, 'Kroger', 'KROGER #0412', -8174, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (125, '2026-01-05', 11, 'Panera Bread', 'PANERA BREAD', -4690, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (126, '2026-01-06', 12, 'Kroger', 'KROGER #0412', -10242, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (127, '2026-01-06', 11, 'Shell', 'SHELL OIL 5741', -3969, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (128, '2026-01-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (129, '2026-01-07', 11, 'Shell', 'SHELL OIL 5741', -5894, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (130, '2026-01-08', 11, 'Costco', 'COSTCO WHSE #1187', -9043, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (131, '2026-01-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -16861, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (132, '2026-01-09', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (133, '2026-01-10', 11, 'Old Navy', 'OLD NAVY', -6487, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (134, '2026-01-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (135, '2026-01-14', 1, 'Metro Water', 'METRO WATER DEPT', -4045, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (136, '2026-01-15', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (137, '2026-01-15', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (138, '2026-01-16', 12, 'Kroger', 'KROGER #0412', -3743, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (139, '2026-01-17', 12, 'Kroger', 'KROGER #0412', -11112, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (140, '2026-01-17', 11, 'Home Depot', 'THE HOME DEPOT #2201', -14642, 15, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (141, '2026-01-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (142, '2026-01-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (143, '2026-01-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (144, '2026-01-23', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (145, '2026-01-24', 11, 'Chipotle', 'CHIPOTLE', -3613, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (146, '2026-01-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (147, '2026-01-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (148, '2026-01-25', 12, 'Kroger', 'KROGER #0412', -15030, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (149, '2026-01-25', 11, 'Chipotle', 'CHIPOTLE', -3903, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (150, '2026-01-25', 11, 'Shell', 'SHELL OIL 5741', -5317, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (151, '2026-01-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (152, '2026-01-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (153, '2026-01-27', 11, 'Costco', 'COSTCO WHSE #1187', -22522, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (154, '2026-01-28', 2, 'Interest', 'INTEREST PAID', 3300, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (155, '2026-01-28', 11, 'Shell', 'SHELL OIL 5741', -4959, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (156, '2026-01-30', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (157, '2026-01-30', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (158, '2026-02-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (159, '2026-02-01', 12, 'Kroger', 'KROGER #0412', -4387, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (160, '2026-02-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (161, '2026-02-02', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (162, '2026-02-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (163, '2026-02-03', 12, 'Kroger', 'KROGER #0412', -14818, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (164, '2026-02-04', 11, 'Chipotle', 'CHIPOTLE', -4686, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (165, '2026-02-04', 11, 'Shell', 'SHELL OIL 5741', -3376, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (166, '2026-02-05', 11, 'Costco', 'COSTCO WHSE #1187', -21020, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (167, '2026-02-06', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (168, '2026-02-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (169, '2026-02-07', 11, 'Shell', 'SHELL OIL 5741', -3752, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (170, '2026-02-08', 12, 'Kroger', 'KROGER #0412', -10856, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (171, '2026-02-08', 11, 'Amazon', 'AMAZON', -12431, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (172, '2026-02-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -13095, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (173, '2026-02-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (174, '2026-02-13', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (175, '2026-02-13', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (176, '2026-02-14', 1, 'Metro Water', 'METRO WATER DEPT', -3947, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (177, '2026-02-14', 11, 'Starbucks', 'STARBUCKS', -3149, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (178, '2026-02-14', 11, 'Target', 'TARGET', -3794, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (179, '2026-02-16', 11, 'Costco', 'COSTCO WHSE #1187', -11856, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (180, '2026-02-17', 12, 'Kroger', 'KROGER #0412', -6475, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (181, '2026-02-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (182, '2026-02-19', 11, 'Costco', 'COSTCO WHSE #1187', -18372, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (183, '2026-02-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (184, '2026-02-20', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (185, '2026-02-21', 12, 'Kroger', 'KROGER #0412', -4236, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (186, '2026-02-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (187, '2026-02-22', 11, 'Chipotle', 'CHIPOTLE', -4651, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (188, '2026-02-24', 11, 'Shell', 'SHELL OIL 5741', -4184, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (189, '2026-02-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (190, '2026-02-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (191, '2026-02-26', 11, 'Local Taco', 'LOCAL TACO', -3124, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (192, '2026-02-26', 11, 'Petco', 'PETCO 1290', -8099, 24, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (193, '2026-02-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (194, '2026-02-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (195, '2026-02-27', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (196, '2026-02-27', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (197, '2026-02-28', 2, 'Interest', 'INTEREST PAID', 2817, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (198, '2026-02-28', 12, 'Kroger', 'KROGER #0412', -7630, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (199, '2026-02-28', 11, 'Shell', 'SHELL OIL 5741', -3517, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (200, '2026-03-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (201, '2026-03-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (202, '2026-03-02', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (203, '2026-03-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (204, '2026-03-03', 11, 'Old Navy', 'OLD NAVY', -12142, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (205, '2026-03-03', 11, 'Petco', 'PETCO 1290', -6889, 24, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (206, '2026-03-03', 11, 'Amazon Prime', 'AMAZON PRIME MEMBERSHIP', -13900, 27, '', 1, 13, 0);
INSERT INTO "transactions" VALUES (207, '2026-03-04', 11, 'Home Depot', 'THE HOME DEPOT #2201', -28365, 15, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (208, '2026-03-06', 12, 'Kroger', 'KROGER #0412', -8580, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (209, '2026-03-06', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (210, '2026-03-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (211, '2026-03-07', 11, 'Panera Bread', 'PANERA BREAD', -2440, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (212, '2026-03-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -10234, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (213, '2026-03-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (214, '2026-03-13', 12, 'Kroger', 'KROGER #0412', -14781, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (215, '2026-03-13', 11, 'Costco', 'COSTCO WHSE #1187', -8039, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (216, '2026-03-13', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (217, '2026-03-13', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (218, '2026-03-13', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 249880, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (219, '2026-03-13', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (220, '2026-03-14', 1, 'Metro Water', 'METRO WATER DEPT', -6098, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (221, '2026-03-14', 11, 'Starbucks', 'STARBUCKS', -4919, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (222, '2026-03-16', 12, 'Kroger', 'KROGER #0412', -6172, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (223, '2026-03-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (224, '2026-03-19', 11, 'Chipotle', 'CHIPOTLE', -5162, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (225, '2026-03-19', 11, 'Shell', 'SHELL OIL 5741', -4583, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (226, '2026-03-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (227, '2026-03-20', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (228, '2026-03-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (229, '2026-03-22', 11, 'Pizza Palace', 'PIZZA PALACE', -5054, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (230, '2026-03-24', 11, 'Chipotle', 'CHIPOTLE', -2544, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (231, '2026-03-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (232, '2026-03-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (233, '2026-03-25', 12, 'Kroger', 'KROGER #0412', -14109, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (234, '2026-03-26', 11, 'Starbucks', 'STARBUCKS', -5468, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (235, '2026-03-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (236, '2026-03-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (237, '2026-03-28', 2, 'Interest', 'INTEREST PAID', 3469, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (238, '2026-03-28', 11, 'Shell', 'SHELL OIL 5741', -4740, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (239, '2026-03-31', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (240, '2026-03-31', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (241, '2026-04-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (242, '2026-04-01', 11, 'Chipotle', 'CHIPOTLE', -3441, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (243, '2026-04-01', 11, 'Shell', 'SHELL OIL 5741', -5137, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (244, '2026-04-01', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (245, '2026-04-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (246, '2026-04-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (247, '2026-04-03', 11, 'Starbucks', 'STARBUCKS', -6051, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (248, '2026-04-03', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (249, '2026-04-04', 11, 'Pizza Palace', 'PIZZA PALACE', -1054, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (250, '2026-04-05', 11, 'Target', 'TARGET', -4806, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (251, '2026-04-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (252, '2026-04-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -17760, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (253, '2026-04-09', 12, 'Kroger', 'KROGER #0412', -6053, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (254, '2026-04-10', 11, 'Starbucks', 'STARBUCKS', -1578, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (255, '2026-04-10', 11, 'Amazon', 'AMAZON', -9060, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (256, '2026-04-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (257, '2026-04-13', 11, 'Costco', 'COSTCO WHSE #1187', -10356, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (258, '2026-04-14', 1, 'Metro Water', 'METRO WATER DEPT', -5132, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (259, '2026-04-14', 12, 'Kroger', 'KROGER #0412', -11717, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (260, '2026-04-15', 1, 'Venmo', 'VENMO PAYMENT', -6000, 31, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (261, '2026-04-15', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (262, '2026-04-15', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (263, '2026-04-17', 11, 'Panera Bread', 'PANERA BREAD', -2244, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (264, '2026-04-17', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (265, '2026-04-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (266, '2026-04-18', 11, 'Shell', 'SHELL OIL 5741', -4068, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (267, '2026-04-19', 12, 'Kroger', 'KROGER #0412', -10035, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (268, '2026-04-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (269, '2026-04-21', 11, 'Costco', 'COSTCO WHSE #1187', -13400, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (270, '2026-04-21', 11, 'Home Depot', 'THE HOME DEPOT #2201', -25882, 15, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (271, '2026-04-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (272, '2026-04-23', 12, 'Kroger', 'KROGER #0412', -7427, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (273, '2026-04-23', 11, 'Shell', 'SHELL OIL 5741', -4077, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (274, '2026-04-24', 11, 'Target', 'TARGET', -8415, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (275, '2026-04-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (276, '2026-04-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (277, '2026-04-26', 11, 'Shell', 'SHELL OIL 5741', -5097, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (278, '2026-04-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (279, '2026-04-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (280, '2026-04-28', 2, 'Interest', 'INTEREST PAID', 2832, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (281, '2026-04-30', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (282, '2026-04-30', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (283, '2026-05-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (284, '2026-05-01', 12, 'Kroger', 'KROGER #0412', -7669, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (285, '2026-05-01', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (286, '2026-05-01', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (287, '2026-05-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (288, '2026-05-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (289, '2026-05-03', 12, 'Kroger', 'KROGER #0412', -11429, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (290, '2026-05-03', 11, 'Chipotle', 'CHIPOTLE', -6459, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (291, '2026-05-05', 12, 'Kroger', 'KROGER #0412', -11464, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (292, '2026-05-05', 11, 'Shell', 'SHELL OIL 5741', -3321, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (293, '2026-05-06', 11, 'Costco', 'COSTCO WHSE #1187', -21342, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (294, '2026-05-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (295, '2026-05-07', 11, 'Amazon', 'AMAZON', -10026, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (296, '2026-05-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -16828, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (297, '2026-05-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (298, '2026-05-12', 11, 'Shell', 'SHELL OIL 5741', -5807, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (299, '2026-05-14', 1, 'Metro Water', 'METRO WATER DEPT', -4378, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (300, '2026-05-15', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (301, '2026-05-15', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (302, '2026-05-15', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (303, '2026-05-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (304, '2026-05-18', 11, 'Costco', 'COSTCO WHSE #1187', -20702, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (305, '2026-05-18', 11, 'Panera Bread', 'PANERA BREAD', -823, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (306, '2026-05-18', 11, 'Home Depot', 'THE HOME DEPOT #2201', -26756, 15, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (307, '2026-05-19', 11, 'Starbucks', 'STARBUCKS', -4026, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (308, '2026-05-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (309, '2026-05-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (310, '2026-05-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (311, '2026-05-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (312, '2026-05-26', 11, 'Shell', 'SHELL OIL 5741', -6019, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (313, '2026-05-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (314, '2026-05-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (315, '2026-05-27', 12, 'Kroger', 'KROGER #0412', -6959, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (316, '2026-05-28', 2, 'Interest', 'INTEREST PAID', 3527, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (317, '2026-05-29', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (318, '2026-05-29', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (319, '2026-05-29', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (320, '2026-06-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (321, '2026-06-01', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (322, '2026-06-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (323, '2026-06-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (324, '2026-06-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (325, '2026-06-08', 11, 'Local Taco', 'LOCAL TACO', -1837, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (326, '2026-06-08', 11, 'Panera Bread', 'PANERA BREAD', -747, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (327, '2026-06-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -15392, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (328, '2026-06-09', 11, 'Home Depot', 'THE HOME DEPOT #2201', -7000, 15, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (329, '2026-06-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (330, '2026-06-12', 11, 'Local Taco', 'LOCAL TACO', -2492, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (331, '2026-06-12', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (332, '2026-06-13', 11, 'Shell', 'SHELL OIL 5741', -4152, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (333, '2026-06-14', 1, 'Metro Water', 'METRO WATER DEPT', -5228, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (334, '2026-06-14', 12, 'Kroger', 'KROGER #0412', -3810, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (335, '2026-06-14', 11, 'Delta Air Lines', 'DELTA AIR LINES', -68420, 30, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (336, '2026-06-15', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (337, '2026-06-15', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (338, '2026-06-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (339, '2026-06-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (340, '2026-06-20', 11, 'Marriott', 'MARRIOTT HOTELS', -51275, 30, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (341, '2026-06-21', 11, 'Amazon', 'AMAZON', -7868, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (342, '2026-06-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (343, '2026-06-24', 12, 'Kroger', 'KROGER #0412', -15056, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (344, '2026-06-24', 11, 'Costco', 'COSTCO WHSE #1187', -22593, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (345, '2026-06-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (346, '2026-06-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (347, '2026-06-26', 12, 'Kroger', 'KROGER #0412', -13635, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (348, '2026-06-26', 11, 'Costco', 'COSTCO WHSE #1187', -20058, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (349, '2026-06-26', 11, 'Panera Bread', 'PANERA BREAD', -4948, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (350, '2026-06-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (351, '2026-06-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (352, '2026-06-26', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (353, '2026-06-27', 11, 'Old Navy', 'OLD NAVY', -8203, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (354, '2026-06-28', 2, 'Interest', 'INTEREST PAID', 2924, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (355, '2026-06-28', 12, 'Kroger', 'KROGER #0412', -5531, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (356, '2026-06-28', 11, 'Local Taco', 'LOCAL TACO', -840, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (357, '2026-06-28', 11, 'Shell', 'SHELL OIL 5741', -3401, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (358, '2026-06-30', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (359, '2026-06-30', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (360, '2026-07-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (361, '2026-07-01', 11, 'Petco', 'PETCO 1290', -4475, 24, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (362, '2026-07-01', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (363, '2026-07-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (364, '2026-07-02', 12, 'Kroger', 'KROGER #0412', -12360, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (365, '2026-07-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (366, '2026-07-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (367, '2026-07-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -35185, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (368, '2026-07-10', 11, 'Pizza Palace', 'PIZZA PALACE', -4735, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (369, '2026-07-10', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (370, '2026-07-11', 12, 'Kroger', 'KROGER #0412', -8955, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (371, '2026-07-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (372, '2026-07-12', 12, 'Kroger', 'KROGER #0412', -12607, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (373, '2026-07-13', 11, 'Shell', 'SHELL OIL 5741', -5222, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (374, '2026-07-14', 1, 'Metro Water', 'METRO WATER DEPT', -4411, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (375, '2026-07-14', 11, 'Starbucks', 'STARBUCKS', -1034, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (376, '2026-07-14', 11, 'Shell', 'SHELL OIL 5741', -5128, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (377, '2026-07-15', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (378, '2026-07-15', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (379, '2026-07-17', 12, 'Kroger', 'KROGER #0412', -4946, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (380, '2026-07-17', 11, 'Costco', 'COSTCO WHSE #1187', -24660, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (381, '2026-07-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (382, '2026-07-18', 11, 'Shell', 'SHELL OIL 5741', -3569, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (383, '2026-07-19', 12, 'Kroger', 'KROGER #0412', -5876, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (384, '2026-07-19', 11, 'Old Navy', 'OLD NAVY', -5262, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (385, '2026-07-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (386, '2026-07-20', 11, 'Starbucks', 'STARBUCKS', -2546, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (387, '2026-07-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (388, '2026-07-24', 11, 'Chipotle', 'CHIPOTLE', -6180, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (389, '2026-07-24', 11, 'Old Navy', 'OLD NAVY', -12785, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (390, '2026-07-24', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (391, '2026-07-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (392, '2026-07-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (393, '2026-07-26', 11, 'Home Depot', 'THE HOME DEPOT #2201', -18240, 15, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (394, '2026-07-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (395, '2026-07-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (396, '2026-07-28', 2, 'Interest', 'INTEREST PAID', 2887, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (397, '2026-07-31', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (398, '2026-07-31', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (399, '2026-08-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (400, '2026-08-01', 11, 'Panera Bread', 'PANERA BREAD', -887, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (401, '2026-08-01', 11, 'Shell', 'SHELL OIL 5741', -5789, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (402, '2026-08-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (403, '2026-08-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (404, '2026-08-03', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (405, '2026-08-05', 11, 'Shell', 'SHELL OIL 5741', -5103, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (406, '2026-08-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (407, '2026-08-07', 11, 'Pizza Palace', 'PIZZA PALACE', -5054, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (408, '2026-08-07', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (409, '2026-08-08', 11, 'Amazon', 'AMAZON', -3699, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (410, '2026-08-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -28490, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (411, '2026-08-10', 11, 'Costco', 'COSTCO WHSE #1187', -12044, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (412, '2026-08-11', 11, 'Costco', 'COSTCO WHSE #1187', -9681, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (413, '2026-08-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (414, '2026-08-14', 1, 'Metro Water', 'METRO WATER DEPT', -4869, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (415, '2026-08-14', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (416, '2026-08-14', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (417, '2026-08-15', 11, 'Chipotle', 'CHIPOTLE', -3170, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (418, '2026-08-16', 11, 'Shell', 'SHELL OIL 5741', -4359, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (419, '2026-08-17', 12, 'Kroger', 'KROGER #0412', -9415, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (420, '2026-08-17', 12, 'Kroger', 'KROGER #0412', -11798, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (421, '2026-08-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (422, '2026-08-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (423, '2026-08-20', 11, 'Local Taco', 'LOCAL TACO', -5868, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (424, '2026-08-21', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (425, '2026-08-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (426, '2026-08-22', 12, 'Kroger', 'KROGER #0412', -4560, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (427, '2026-08-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (428, '2026-08-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (429, '2026-08-25', 11, 'Costco', 'COSTCO WHSE #1187', -12228, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (430, '2026-08-26', 12, 'Kroger', 'KROGER #0412', -12700, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (431, '2026-08-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (432, '2026-08-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (433, '2026-08-28', 2, 'Interest', 'INTEREST PAID', 3154, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (434, '2026-08-31', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (435, '2026-08-31', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (436, '2026-09-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (437, '2026-09-01', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (438, '2026-09-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (439, '2026-09-02', 11, 'Amazon', 'AMAZON', -4085, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (440, '2026-09-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (441, '2026-09-03', 11, 'Local Taco', 'LOCAL TACO', -5024, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (442, '2026-09-03', 11, 'Pizza Palace', 'PIZZA PALACE', -1458, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (443, '2026-09-04', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (444, '2026-09-05', 12, 'Kroger', 'KROGER #0412', -13518, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (445, '2026-09-06', 11, 'Costco', 'COSTCO WHSE #1187', -21386, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (446, '2026-09-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (447, '2026-09-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -10228, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (448, '2026-09-09', 11, 'Local Taco', 'LOCAL TACO', -5261, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (449, '2026-09-09', 11, 'Panera Bread', 'PANERA BREAD', -2682, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (450, '2026-09-11', 11, 'Amazon', 'AMAZON', -8283, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (451, '2026-09-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (452, '2026-09-13', 11, 'Shell', 'SHELL OIL 5741', -5212, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (453, '2026-09-14', 1, 'Metro Water', 'METRO WATER DEPT', -4373, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (454, '2026-09-14', 11, 'Costco', 'COSTCO WHSE #1187', -22950, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (455, '2026-09-15', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (456, '2026-09-15', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (457, '2026-09-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (458, '2026-09-18', 12, 'Kroger', 'KROGER #0412', -10943, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (459, '2026-09-18', 11, 'Costco', 'COSTCO WHSE #1187', -16026, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (460, '2026-09-18', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (461, '2026-09-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (462, '2026-09-20', 12, 'Kroger', 'KROGER #0412', -13688, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (463, '2026-09-21', 11, 'Local Taco', 'LOCAL TACO', -2083, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (464, '2026-09-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (465, '2026-09-22', 12, 'Kroger', 'KROGER #0412', -10139, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (466, '2026-09-23', 11, 'Shell', 'SHELL OIL 5741', -3820, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (467, '2026-09-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (468, '2026-09-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (469, '2026-09-25', 12, 'Kroger', 'KROGER #0412', -14643, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (470, '2026-09-25', 11, 'Starbucks', 'STARBUCKS', -5422, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (471, '2026-09-25', 11, 'Petco', 'PETCO 1290', -6297, 24, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (472, '2026-09-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (473, '2026-09-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (474, '2026-09-28', 2, 'Interest', 'INTEREST PAID', 3479, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (475, '2026-09-30', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (476, '2026-09-30', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (477, '2026-10-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (478, '2026-10-01', 11, 'Costco', 'COSTCO WHSE #1187', -14999, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (479, '2026-10-01', 11, 'Amazon', 'AMAZON', -10863, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (480, '2026-10-01', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (481, '2026-10-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (482, '2026-10-02', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (483, '2026-10-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (484, '2026-10-03', 11, 'Chipotle', 'CHIPOTLE', -4585, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (485, '2026-10-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (486, '2026-10-08', 11, 'Costco', 'COSTCO WHSE #1187', -16788, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (487, '2026-10-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -21923, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (488, '2026-10-09', 11, 'Costco', 'COSTCO WHSE #1187', -15845, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (489, '2026-10-09', 11, 'Chipotle', 'CHIPOTLE', -2950, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (490, '2026-10-09', 11, 'Amazon', 'AMAZON', -11936, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (491, '2026-10-12', 1, 'Nelnet', 'NELNET STUDENT LOAN', -26540, 21, '', 1, 8, 0);
INSERT INTO "transactions" VALUES (492, '2026-10-12', 12, 'Kroger', 'KROGER #0412', -7233, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (493, '2026-10-12', 11, 'Petco', 'PETCO 1290', -3957, 24, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (494, '2026-10-13', 12, 'Kroger', 'KROGER #0412', -14168, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (495, '2026-10-14', 1, 'Metro Water', 'METRO WATER DEPT', -5561, 2, '', 1, 9, 0);
INSERT INTO "transactions" VALUES (496, '2026-10-15', 11, 'Shell', 'SHELL OIL 5741', -4148, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (497, '2026-10-15', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (498, '2026-10-15', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (499, '2026-10-16', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (500, '2026-10-18', 11, 'Fiberlink Internet', 'FIBERLINK INTERNET', -7000, 2, '', 1, 10, 0);
INSERT INTO "transactions" VALUES (501, '2026-10-19', 11, 'Local Taco', 'LOCAL TACO', -4099, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (502, '2026-10-20', 1, 'State Farm', 'STATE FARM INSURANCE', -16830, 2, '', 1, 11, 0);
INSERT INTO "transactions" VALUES (503, '2026-10-20', 11, 'Panera Bread', 'PANERA BREAD', -3912, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (504, '2026-10-21', 11, 'Home Depot', 'THE HOME DEPOT #2201', -3127, 15, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (505, '2026-10-22', 11, 'Spotify', 'SPOTIFY USA', -1199, 9, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (506, '2026-10-24', 12, 'Kroger', 'KROGER #0412', -12683, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (507, '2026-10-25', 1, 'Transfer to savings', 'ONLINE TRANSFER TO SAVINGS', -40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (508, '2026-10-25', 2, 'Transfer from checking', 'ONLINE TRANSFER FROM CHECKING', 40000, 26, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (509, '2026-10-25', 11, 'Shell', 'SHELL OIL 5741', -5751, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (510, '2026-10-26', 1, 'Card payment', 'EVERYDAY VISA AUTOPAY', -120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (511, '2026-10-26', 11, 'Card payment', 'PAYMENT THANK YOU', 120000, 6, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (512, '2026-10-27', 12, 'Kroger', 'KROGER #0412', -8738, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (513, '2026-10-27', 11, 'Panera Bread', 'PANERA BREAD', -3498, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (514, '2026-10-28', 2, 'Interest', 'INTEREST PAID', 3104, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (515, '2026-10-28', 11, 'Panera Bread', 'PANERA BREAD', -3463, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (516, '2026-10-30', 1, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 237881, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (517, '2026-10-30', 2, 'Brightline Logistics', 'BRIGHTLINE LOGISTICS PAYROLL', 15000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (518, '2026-10-30', 1, 'Riverside Clinic', 'RIVERSIDE CLINIC DIR DEP', 182407, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (519, '2026-11-01', 1, 'Lakeview Mortgage', 'LAKEVIEW LN SRV MTG PYMT', -164518, 21, '', 1, 3, 0);
INSERT INTO "transactions" VALUES (520, '2026-11-02', 11, 'Planet Fitness', 'PLANET FITNESS CLUB FEES', -2499, 14, '', 1, 4, 0);
INSERT INTO "transactions" VALUES (521, '2026-11-02', 1, 'Rental income', 'ZELLE FROM J MORALES RENT', 95000, 17, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (522, '2026-11-03', 1, 'Northside Credit Union', 'NSCU AUTO LOAN PMT', -41200, 21, '', 1, 5, 0);
INSERT INTO "transactions" VALUES (523, '2026-11-03', 11, 'Panera Bread', 'PANERA BREAD', -4271, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (524, '2026-11-04', 11, 'Shell', 'SHELL OIL 5741', -5509, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (525, '2026-11-05', 12, 'Kroger', 'KROGER #0412', -6482, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (526, '2026-11-06', 11, 'Chipotle', 'CHIPOTLE', -3820, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (527, '2026-11-07', 11, 'Netflix', 'NETFLIX.COM', -1549, 9, '', 1, 6, 0);
INSERT INTO "transactions" VALUES (528, '2026-11-07', 11, 'Costco', 'COSTCO WHSE #1187', -15240, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (529, '2026-11-08', 11, 'Amazon', 'AMAZON', -8645, 27, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (530, '2026-11-09', 1, 'City Power & Light', 'CITY POWER LIGHT UTIL BILL', -20467, 2, '', 1, 7, 0);
INSERT INTO "transactions" VALUES (531, '2026-11-09', 11, 'Local Taco', 'LOCAL TACO', -3680, 7, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (532, '2026-11-10', 12, 'Kroger', 'KROGER #0412', -9317, 13, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (533, '2026-11-11', 11, 'Shell', 'SHELL OIL 5741', -4862, 1, '', 1, NULL, 0);
INSERT INTO "transactions" VALUES (534, '2026-11-12', 11, 'Panera Bread', 'PANERA BREAD', -3144, 7, '', 1, NULL, 0);
CREATE TABLE recurring (
  id INTEGER PRIMARY KEY,
  -- Transactions from this merchant (case-insensitive) belong to it.
  merchant TEXT NOT NULL CHECK (length(trim(merchant)) > 0),
  name TEXT NOT NULL CHECK (length(trim(name)) > 0),
  frequency TEXT NOT NULL CHECK (
    frequency IN ('weekly', 'biweekly', 'monthly', 'quarterly', 'semiannual', 'yearly')
  ),
  -- 'near' takes only charges near `reference_amount`, for merchants that also
  -- have one-off purchases; 'any' takes every charge, for bills that swing.
  match_mode TEXT NOT NULL CHECK (match_mode IN ('any', 'near')),
  reference_amount INTEGER CHECK (reference_amount > 0),
  -- The amount counted: the latest charge, or the last year's average.
  amount_mode TEXT NOT NULL CHECK (amount_mode IN ('latest', 'average')),
  -- For payments entered by hand, which may have no transactions.
  manual_amount INTEGER CHECK (manual_amount > 0),
  -- A date it's charged, for payments entered by hand.
  anchor_date TEXT,
  category_id INTEGER REFERENCES categories (id) ON DELETE SET NULL,
  account_id INTEGER REFERENCES accounts (id) ON DELETE SET NULL,
  -- A card's annual fee follows the card.
  card_id INTEGER UNIQUE REFERENCES cards (account_id) ON DELETE CASCADE,
  status TEXT NOT NULL CHECK (status IN ('suggested', 'active', 'ended', 'dismissed')),
  -- When someone last said it's still going, to quiet "did it end?".
  checked_at TEXT,
  created_at TEXT NOT NULL
) STRICT;
INSERT INTO "recurring" VALUES (1, 'Everyday Visa annual fee', 'Everyday Visa annual fee', 'yearly', 'near', NULL, 'latest', 9500, '2026-04-01', NULL, 11, 11, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (2, 'Grocery Cash Card annual fee', 'Grocery Cash Card annual fee', 'yearly', 'near', NULL, 'latest', 9500, '2026-09-01', NULL, 12, 12, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (3, 'Lakeview Mortgage', 'Lakeview Mortgage', 'monthly', 'any', 164518, 'latest', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (4, 'Planet Fitness', 'Planet Fitness', 'monthly', 'any', 2499, 'latest', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (5, 'Northside Credit Union', 'Northside Credit Union', 'monthly', 'any', 41200, 'latest', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (6, 'Netflix', 'Netflix', 'monthly', 'any', 1549, 'latest', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (7, 'City Power & Light', 'City Power & Light', 'monthly', 'any', 17500, 'average', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (8, 'Nelnet', 'Nelnet', 'monthly', 'any', 26540, 'latest', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (9, 'Metro Water', 'Metro Water', 'monthly', 'any', 4869, 'average', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (10, 'Fiberlink Internet', 'Fiberlink Internet', 'monthly', 'any', 7000, 'latest', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (11, 'State Farm', 'State Farm', 'monthly', 'any', 16830, 'latest', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (12, 'Spotify', 'Spotify', 'monthly', 'any', 1199, 'average', NULL, NULL, NULL, NULL, NULL, 'suggested', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (13, 'Amazon Prime', 'Amazon Prime', 'yearly', 'near', 13900, 'latest', NULL, NULL, NULL, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
INSERT INTO "recurring" VALUES (14, 'Car registration', 'Car registration', 'yearly', 'any', 14800, 'latest', 14800, '2027-03-15', 1, NULL, NULL, 'active', NULL, '2026-11-06T12:00:00.000Z');
CREATE TABLE agent_keys (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL CHECK (length(trim(name)) > 0),
  hash TEXT NOT NULL UNIQUE,
  created_at TEXT NOT NULL,
  last_used_at TEXT
) STRICT;
CREATE INDEX activity_at ON activity (at DESC, id DESC);
CREATE INDEX balances_by_account ON balances (account_id, as_of DESC, id DESC);
CREATE INDEX card_bonuses_by_card ON card_bonuses (card_id);
CREATE INDEX transactions_by_date ON transactions (date);
CREATE INDEX transactions_by_merchant ON transactions (merchant COLLATE NOCASE);
CREATE INDEX transactions_by_category ON transactions (category_id, date);
CREATE INDEX transactions_for_duplicates ON transactions (account_id, date, amount);
CREATE INDEX recurring_by_merchant ON recurring (merchant COLLATE NOCASE);
CREATE INDEX transactions_by_recurring ON transactions (recurring_id);
COMMIT;
