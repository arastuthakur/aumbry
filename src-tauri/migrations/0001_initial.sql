PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_migrations (version INTEGER PRIMARY KEY, applied_at TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS accounts (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL UNIQUE,
  account_type TEXT NOT NULL CHECK(account_type IN ('bank','credit_card','credit_line','loan','cash','wallet')),
  issuer TEXT,
  opening_balance_minor INTEGER NOT NULL DEFAULT 0,
  credit_limit_minor INTEGER,
  annual_interest_bps INTEGER,
  is_active INTEGER NOT NULL DEFAULT 1 CHECK(is_active IN (0,1)),
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
CREATE TABLE IF NOT EXISTS categories (
  id TEXT PRIMARY KEY NOT NULL,
  name TEXT NOT NULL,
  parent_id TEXT REFERENCES categories(id),
  direction TEXT NOT NULL CHECK(direction IN ('income','expense')),
  UNIQUE(name, parent_id, direction)
);
CREATE TABLE IF NOT EXISTS transactions (
  id TEXT PRIMARY KEY NOT NULL,
  transaction_date TEXT NOT NULL,
  description TEXT NOT NULL,
  amount_minor INTEGER NOT NULL CHECK(amount_minor > 0),
  direction TEXT NOT NULL CHECK(direction IN ('income','expense')),
  transaction_type TEXT NOT NULL CHECK(transaction_type IN ('standard','transfer','card_payment','credit_line_draw','credit_line_repayment','loan_payment','interest','fee')),
  account_id TEXT NOT NULL REFERENCES accounts(id),
  counterparty_account_id TEXT REFERENCES accounts(id),
  category_id TEXT REFERENCES categories(id),
  payment_method TEXT NOT NULL,
  status TEXT NOT NULL DEFAULT 'cleared' CHECK(status IN ('pending','cleared','reversed')),
  note TEXT,
  reference TEXT,
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
  CHECK((transaction_type = 'standard') OR counterparty_account_id IS NOT NULL)
);
CREATE INDEX IF NOT EXISTS idx_transactions_date ON transactions(transaction_date DESC);
CREATE INDEX IF NOT EXISTS idx_transactions_account_date ON transactions(account_id, transaction_date DESC);
CREATE INDEX IF NOT EXISTS idx_transactions_status ON transactions(status);
