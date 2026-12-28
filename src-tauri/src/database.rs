use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};
use thiserror::Error;

const INITIAL_MIGRATION: &str = include_str!("../migrations/0001_initial.sql");

#[derive(Debug, Error)]
pub enum FinanceError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("file error: {0}")]
    File(#[from] std::io::Error),
    #[error("invalid financial input: {0}")]
    Validation(String),
}

/// Amounts are integer paise, serialized as numbers. No monetary float enters this boundary.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewTransaction {
    pub id: String,
    pub transaction_date: String,
    pub description: String,
    pub amount_minor: i64,
    pub direction: String,
    pub transaction_type: String,
    pub account_id: String,
    pub counterparty_account_id: Option<String>,
    pub category_id: Option<String>,
    pub payment_method: String,
    pub status: String,
    pub note: Option<String>,
    pub reference: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionRecord {
    pub id: String,
    pub transaction_date: String,
    pub description: String,
    pub amount_minor: i64,
    pub direction: String,
    pub transaction_type: String,
    pub account_id: String,
    pub payment_method: String,
    pub status: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountSummary {
    pub id: String,
    pub name: String,
    pub account_type: String,
    pub current_balance_minor: i64,
    pub credit_limit_minor: Option<i64>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardSnapshot {
    pub month_income_minor: i64,
    pub month_expense_minor: i64,
    pub net_savings_minor: i64,
    pub total_credit_outstanding_minor: i64,
    pub total_available_credit_minor: i64,
    pub accounts: Vec<AccountSummary>,
}

pub struct FinanceDatabase { connection: Connection }

impl FinanceDatabase {
    pub fn open(path: &Path) -> Result<Self, FinanceError> {
        if let Some(parent) = path.parent() { fs::create_dir_all(parent)?; }
        let connection = Connection::open(path)?;
        connection.execute_batch("PRAGMA foreign_keys = ON; PRAGMA journal_mode = WAL; PRAGMA synchronous = FULL;")?;
        connection.execute_batch(INITIAL_MIGRATION)?;
        connection.execute("INSERT OR IGNORE INTO schema_migrations(version, applied_at) VALUES(1, CURRENT_TIMESTAMP)", [])?;
        Ok(Self { connection })
    }

    pub fn create_transaction(&mut self, input: NewTransaction) -> Result<TransactionRecord, FinanceError> {
        validate_transaction(&input)?;
        let sql_transaction = self.connection.transaction()?;
        let account_exists: Option<String> = sql_transaction.query_row("SELECT id FROM accounts WHERE id = ?1 AND is_active = 1", [&input.account_id], |row| row.get(0)).optional()?;
        if account_exists.is_none() { return Err(FinanceError::Validation("source account does not exist or is inactive".into())); }
        if let Some(counterparty) = &input.counterparty_account_id {
            if counterparty == &input.account_id { return Err(FinanceError::Validation("source and destination account must differ".into())); }
            let exists: Option<String> = sql_transaction.query_row("SELECT id FROM accounts WHERE id = ?1 AND is_active = 1", [counterparty], |row| row.get(0)).optional()?;
            if exists.is_none() { return Err(FinanceError::Validation("destination account does not exist or is inactive".into())); }
        }
        sql_transaction.execute(
            "INSERT INTO transactions (id, transaction_date, description, amount_minor, direction, transaction_type, account_id, counterparty_account_id, category_id, payment_method, status, note, reference) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![input.id, input.transaction_date, input.description, input.amount_minor, input.direction, input.transaction_type, input.account_id, input.counterparty_account_id, input.category_id, input.payment_method, input.status, input.note, input.reference],
        )?;
        sql_transaction.commit()?;
        Ok(TransactionRecord { id: input.id, transaction_date: input.transaction_date, description: input.description, amount_minor: input.amount_minor, direction: input.direction, transaction_type: input.transaction_type, account_id: input.account_id, payment_method: input.payment_method, status: input.status })
    }

    pub fn list_transactions(&self, limit: u32) -> Result<Vec<TransactionRecord>, FinanceError> {
        let mut statement = self.connection.prepare("SELECT id, transaction_date, description, amount_minor, direction, transaction_type, account_id, payment_method, status FROM transactions ORDER BY transaction_date DESC, created_at DESC LIMIT ?1")?;
        let records = statement.query_map([i64::from(limit.min(500))], row_to_transaction)?.collect::<Result<Vec<_>, _>>()?;
        Ok(records)
    }

    pub fn list_accounts(&self) -> Result<Vec<AccountSummary>, FinanceError> {
        let mut statement = self.connection.prepare(
            "SELECT a.id, a.name, a.account_type, a.opening_balance_minor + COALESCE(SUM(CASE WHEN t.status IN ('cleared','pending') THEN CASE WHEN a.account_type IN ('credit_card','credit_line','loan') THEN CASE t.direction WHEN 'expense' THEN t.amount_minor ELSE -t.amount_minor END ELSE CASE t.direction WHEN 'income' THEN t.amount_minor ELSE -t.amount_minor END END ELSE 0 END),0), a.credit_limit_minor FROM accounts a LEFT JOIN transactions t ON t.account_id = a.id GROUP BY a.id ORDER BY a.name"
        )?;
        let accounts = statement.query_map([], |row| Ok(AccountSummary { id: row.get(0)?, name: row.get(1)?, account_type: row.get(2)?, current_balance_minor: row.get(3)?, credit_limit_minor: row.get(4)? }))?.collect::<Result<Vec<_>, _>>()?;
        Ok(accounts)
    }

    pub fn dashboard(&self) -> Result<DashboardSnapshot, FinanceError> {
        let (income, expense): (i64, i64) = self.connection.query_row(
            "SELECT COALESCE(SUM(CASE WHEN direction='income' AND transaction_type='standard' AND status='cleared' THEN amount_minor ELSE 0 END), 0), COALESCE(SUM(CASE WHEN direction='expense' AND transaction_type IN ('standard','interest','fee') AND status='cleared' THEN amount_minor ELSE 0 END), 0) FROM transactions WHERE substr(transaction_date,1,7) = strftime('%Y-%m','now')", [], |row| Ok((row.get(0)?, row.get(1)?))
        )?;
        let accounts = self.list_accounts()?;
        let credit_outstanding: i64 = accounts.iter().filter(|account| account.account_type == "credit_card").map(|account| account.current_balance_minor.max(0)).sum();
        let credit_limit: i64 = accounts.iter().filter_map(|account| account.credit_limit_minor).sum();
        Ok(DashboardSnapshot { month_income_minor: income, month_expense_minor: expense, net_savings_minor: income - expense, total_credit_outstanding_minor: credit_outstanding, total_available_credit_minor: (credit_limit - credit_outstanding).max(0), accounts })
    }
}

fn row_to_transaction(row: &rusqlite::Row<'_>) -> rusqlite::Result<TransactionRecord> {
    Ok(TransactionRecord { id: row.get(0)?, transaction_date: row.get(1)?, description: row.get(2)?, amount_minor: row.get(3)?, direction: row.get(4)?, transaction_type: row.get(5)?, account_id: row.get(6)?, payment_method: row.get(7)?, status: row.get(8)? })
}

fn validate_transaction(input: &NewTransaction) -> Result<(), FinanceError> {
    if input.id.trim().is_empty() || input.description.trim().is_empty() { return Err(FinanceError::Validation("transaction id and description are required".into())); }
    if input.amount_minor <= 0 { return Err(FinanceError::Validation("amount must be a positive integer number of paise".into())); }
    if !matches!(input.direction.as_str(), "income" | "expense") { return Err(FinanceError::Validation("direction must be income or expense".into())); }
    if !matches!(input.status.as_str(), "pending" | "cleared" | "reversed") { return Err(FinanceError::Validation("invalid transaction status".into())); }
    if !matches!(input.transaction_type.as_str(), "standard" | "transfer" | "card_payment" | "credit_line_draw" | "credit_line_repayment" | "loan_payment" | "interest" | "fee") { return Err(FinanceError::Validation("invalid transaction type".into())); }
    let needs_counterparty = input.transaction_type != "standard" && input.transaction_type != "interest" && input.transaction_type != "fee";
    if needs_counterparty != input.counterparty_account_id.is_some() { return Err(FinanceError::Validation("transfers, payments and drawdowns require exactly one counterparty account".into())); }
    if input.transaction_date.len() != 10 || !input.transaction_date.as_bytes().get(4).is_some_and(|b| *b == b'-') || !input.transaction_date.as_bytes().get(7).is_some_and(|b| *b == b'-') { return Err(FinanceError::Validation("date must use ISO format YYYY-MM-DD".into())); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    fn db() -> FinanceDatabase {
        let dir = tempdir().unwrap();
        // Leak for the duration of the test process: connection owns the created file.
        let path = dir.keep().join("test.sqlite3");
        let database = FinanceDatabase::open(&path).unwrap();
        database.connection.execute("INSERT INTO accounts(id,name,account_type,credit_limit_minor) VALUES ('example-card','Example card','credit_card',20000000)", []).unwrap();
        database
    }

    #[test]
    fn card_expense_increases_outstanding_but_not_income() {
        let mut database = db();
        database.create_transaction(NewTransaction { id:"purchase".into(), transaction_date:"2027-01-10".into(), description:"Groceries".into(), amount_minor:482550, direction:"expense".into(), transaction_type:"standard".into(), account_id:"example-card".into(), counterparty_account_id:None, category_id:None, payment_method:"Credit Card".into(), status:"cleared".into(), note:None, reference:None }).unwrap();
        let account = database.list_accounts().unwrap().pop().unwrap();
        assert_eq!(account.current_balance_minor, 482550);
    }

    #[test]
    fn rejects_fractional_or_negative_minor_amounts_at_the_backend_boundary() {
        let mut database = db();
        let result = database.create_transaction(NewTransaction { id:"bad".into(), transaction_date:"2027-01-10".into(), description:"Bad".into(), amount_minor:0, direction:"expense".into(), transaction_type:"standard".into(), account_id:"example-card".into(), counterparty_account_id:None, category_id:None, payment_method:"UPI".into(), status:"cleared".into(), note:None, reference:None });
        assert!(matches!(result, Err(FinanceError::Validation(_))));
    }
}
