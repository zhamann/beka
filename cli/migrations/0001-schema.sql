CREATE TABLE members (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE
    CONSTRAINT "A member needs a name." CHECK (trim(name) <> ''),
  details TEXT NOT NULL DEFAULT ''
) STRICT;

CREATE TABLE accounts (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE
    CONSTRAINT "An account needs a name." CHECK (trim(name) <> ''),
  kind TEXT NOT NULL
    CONSTRAINT "An account's kind is checking, savings, credit_card or loan." CHECK (
      kind IN ('checking', 'savings', 'credit_card', 'loan')
    ),
  owner_id INTEGER REFERENCES members (id) ON DELETE RESTRICT,
  interest_rate REAL
    CONSTRAINT "Only loans have an interest rate, and it's a percent from 0 to 100." CHECK (
      interest_rate IS NULL OR (kind = 'loan' AND interest_rate >= 0 AND interest_rate < 100)
    ),
  minimum_payment_cents INTEGER
    CONSTRAINT "Only loans have a minimum payment, and it can't be negative." CHECK (
      minimum_payment_cents IS NULL OR (kind = 'loan' AND minimum_payment_cents >= 0)
    ),
  annual_fee_cents INTEGER
    CONSTRAINT "Only credit cards have an annual fee, and it can't be negative." CHECK (
      annual_fee_cents IS NULL OR (kind = 'credit_card' AND annual_fee_cents >= 0)
    ),
  annual_fee_month INTEGER
    CONSTRAINT "Only credit cards have an annual fee month, and it's 1 to 12." CHECK (
      annual_fee_month IS NULL OR (kind = 'credit_card' AND annual_fee_month BETWEEN 1 AND 12)
    ),
  archived INTEGER NOT NULL DEFAULT 0
    CONSTRAINT "Archived is true or false." CHECK (archived IN (0, 1)),
  details TEXT NOT NULL DEFAULT ''
) STRICT;

CREATE TABLE categories (
  id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE COLLATE NOCASE
    CONSTRAINT "A category needs a name." CHECK (trim(name) <> ''),
  type TEXT NOT NULL
    CONSTRAINT "A category's type is spending, income or excluded." CHECK (
      type IN ('spending', 'income', 'excluded')
    ),
  builtin INTEGER NOT NULL DEFAULT 0 CHECK (builtin IN (0, 1))
) STRICT;

INSERT INTO categories (name, type, builtin) VALUES ('Uncategorized', 'spending', 1);

CREATE TRIGGER categories_builtin_kept BEFORE UPDATE ON categories
WHEN OLD.builtin = 1
  AND (NEW.name IS NOT OLD.name OR NEW.type IS NOT OLD.type OR NEW.builtin IS NOT OLD.builtin)
BEGIN
  SELECT RAISE(ABORT, 'Uncategorized is built in, so it can''t be renamed or retyped.');
END;

CREATE TRIGGER categories_builtin_not_deleted BEFORE DELETE ON categories
WHEN OLD.builtin = 1
BEGIN
  SELECT RAISE(ABORT, 'Uncategorized is built in, so it can''t be deleted.');
END;

CREATE TRIGGER categories_builtin_not_added BEFORE INSERT ON categories
WHEN NEW.builtin = 1
BEGIN
  SELECT RAISE(ABORT, 'Only Uncategorized is built in.');
END;

CREATE TABLE imports (
  id INTEGER PRIMARY KEY,
  imported_at TEXT NOT NULL,
  account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE RESTRICT,
  file_name TEXT NOT NULL DEFAULT '',
  added INTEGER NOT NULL CONSTRAINT "An import's counts can't be negative." CHECK (added >= 0),
  skipped INTEGER NOT NULL CONSTRAINT "An import's counts can't be negative." CHECK (skipped >= 0)
) STRICT;

CREATE TABLE recurring (
  id INTEGER PRIMARY KEY,
  merchant TEXT NOT NULL
    CONSTRAINT "A recurring payment needs a merchant." CHECK (trim(merchant) <> ''),
  name TEXT NOT NULL
    CONSTRAINT "A recurring payment needs a name." CHECK (trim(name) <> ''),
  frequency TEXT NOT NULL
    CONSTRAINT "A recurring payment's frequency is weekly, biweekly, monthly, quarterly, semiannual or yearly." CHECK (
      frequency IN ('weekly', 'biweekly', 'monthly', 'quarterly', 'semiannual', 'yearly')
    ),
  match_mode TEXT NOT NULL
    CONSTRAINT "A recurring payment's match mode is any or near." CHECK (match_mode IN ('any', 'near')),
  reference_amount_cents INTEGER
    CONSTRAINT "A recurring payment's reference amount is above zero." CHECK (reference_amount_cents > 0),
  amount_mode TEXT NOT NULL
    CONSTRAINT "A recurring payment's amount mode is latest or average." CHECK (
      amount_mode IN ('latest', 'average')
    ),
  manual_amount_cents INTEGER
    CONSTRAINT "A recurring payment's manual amount is above zero." CHECK (manual_amount_cents > 0),
  anchor_date TEXT
    CONSTRAINT "Dates are written YYYY-MM-DD." CHECK (anchor_date IS date(anchor_date)),
  category_id INTEGER REFERENCES categories (id) ON DELETE SET NULL,
  account_id INTEGER REFERENCES accounts (id) ON DELETE SET NULL,
  card_id INTEGER UNIQUE REFERENCES accounts (id) ON DELETE CASCADE,
  status TEXT NOT NULL
    CONSTRAINT "A recurring payment's status is active, ended or dismissed." CHECK (
      status IN ('active', 'ended', 'dismissed')
    ),
  checked_at TEXT,
  created_at TEXT NOT NULL
) STRICT;

CREATE INDEX recurring_by_merchant ON recurring (merchant COLLATE NOCASE);

CREATE TABLE transactions (
  id INTEGER PRIMARY KEY,
  date TEXT NOT NULL CONSTRAINT "Dates are written YYYY-MM-DD." CHECK (date IS date(date)),
  account_id INTEGER NOT NULL REFERENCES accounts (id) ON DELETE RESTRICT,
  merchant TEXT NOT NULL
    CONSTRAINT "A transaction needs a merchant." CHECK (trim(merchant) <> ''),
  description TEXT NOT NULL DEFAULT '',
  amount_cents INTEGER NOT NULL,
  category_id INTEGER NOT NULL REFERENCES categories (id) ON DELETE RESTRICT,
  recurring_id INTEGER REFERENCES recurring (id) ON DELETE SET NULL,
  not_recurring INTEGER NOT NULL DEFAULT 0 CHECK (not_recurring IN (0, 1)),
  import_id INTEGER REFERENCES imports (id) ON DELETE CASCADE
) STRICT;

CREATE INDEX transactions_by_date ON transactions (date);
CREATE INDEX transactions_by_merchant ON transactions (merchant COLLATE NOCASE);
CREATE INDEX transactions_by_category ON transactions (category_id, date);
CREATE INDEX transactions_by_recurring ON transactions (recurring_id);
CREATE INDEX transactions_by_import ON transactions (import_id);
CREATE INDEX transactions_for_duplicates ON transactions (account_id, date, amount_cents);

CREATE TABLE jobs (
  id INTEGER PRIMARY KEY,
  member_id INTEGER NOT NULL REFERENCES members (id) ON DELETE RESTRICT,
  employer TEXT NOT NULL
    CONSTRAINT "A job needs an employer." CHECK (trim(employer) <> ''),
  deposit_account_id INTEGER REFERENCES accounts (id) ON DELETE RESTRICT,
  details TEXT NOT NULL DEFAULT ''
) STRICT;

CREATE TABLE paystubs (
  id INTEGER PRIMARY KEY,
  job_id INTEGER NOT NULL REFERENCES jobs (id) ON DELETE RESTRICT,
  date TEXT NOT NULL CONSTRAINT "Dates are written YYYY-MM-DD." CHECK (date IS date(date)),
  gross_cents INTEGER NOT NULL
    CONSTRAINT "A paystub's gross pay can't be negative." CHECK (gross_cents >= 0),
  net_cents INTEGER NOT NULL
    CONSTRAINT "A paystub's net pay can't be negative." CHECK (net_cents >= 0),
  lines TEXT NOT NULL DEFAULT '[]'
) STRICT;

CREATE INDEX paystubs_by_job ON paystubs (job_id, date);

CREATE TRIGGER paystubs_lines_checked_on_insert BEFORE INSERT ON paystubs
WHEN CASE
  WHEN NOT json_valid(NEW.lines) THEN 1
  WHEN json_type(NEW.lines) <> 'array' THEN 1
  ELSE EXISTS (
    SELECT 1 FROM json_each(NEW.lines) AS line
    WHERE line.type <> 'object'
      OR (SELECT count(*) FROM json_each(line.value)) <> 3
      OR json_type(line.value, '$.name') IS NOT 'text'
      OR trim(json_extract(line.value, '$.name')) = ''
      OR json_type(line.value, '$.amount_cents') IS NOT 'integer'
      OR json_type(line.value, '$.kind') IS NOT 'text'
      OR json_extract(line.value, '$.kind') NOT IN ('tax', 'pre_tax', 'post_tax', 'employer')
  )
END
BEGIN
  SELECT RAISE(ABORT, 'Each paystub line is {name, amount_cents, kind}, with whole cents and a kind of tax, pre_tax, post_tax or employer.');
END;

CREATE TRIGGER paystubs_lines_checked_on_update BEFORE UPDATE OF lines ON paystubs
WHEN CASE
  WHEN NOT json_valid(NEW.lines) THEN 1
  WHEN json_type(NEW.lines) <> 'array' THEN 1
  ELSE EXISTS (
    SELECT 1 FROM json_each(NEW.lines) AS line
    WHERE line.type <> 'object'
      OR (SELECT count(*) FROM json_each(line.value)) <> 3
      OR json_type(line.value, '$.name') IS NOT 'text'
      OR trim(json_extract(line.value, '$.name')) = ''
      OR json_type(line.value, '$.amount_cents') IS NOT 'integer'
      OR json_type(line.value, '$.kind') IS NOT 'text'
      OR json_extract(line.value, '$.kind') NOT IN ('tax', 'pre_tax', 'post_tax', 'employer')
  )
END
BEGIN
  SELECT RAISE(ABORT, 'Each paystub line is {name, amount_cents, kind}, with whole cents and a kind of tax, pre_tax, post_tax or employer.');
END;

CREATE TABLE notes (
  id INTEGER PRIMARY KEY,
  topic TEXT NOT NULL CONSTRAINT "A note needs a topic." CHECK (trim(topic) <> ''),
  text TEXT NOT NULL CONSTRAINT "A note needs text." CHECK (trim(text) <> ''),
  created TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
  updated TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
) STRICT;

CREATE TABLE activity (
  id INTEGER PRIMARY KEY,
  at TEXT NOT NULL,
  table_name TEXT NOT NULL,
  row_id INTEGER NOT NULL,
  action TEXT NOT NULL CHECK (action IN ('insert', 'update', 'delete')),
  before TEXT,
  after TEXT
) STRICT;

CREATE INDEX activity_by_row ON activity (table_name, row_id);
