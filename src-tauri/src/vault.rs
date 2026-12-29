use rusqlite::{params, Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::{fs, path::Path};

#[derive(Serialize)]
pub struct Note { pub id: String, pub title: String, pub body: String, pub updated_at: String }
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LedgerEntry { pub id: String, pub transaction_date: String, pub description: String, pub amount_minor: i64, pub direction: String, pub category: String, pub account: String }
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LedgerInput { pub id: String, pub transaction_date: String, pub description: String, pub amount: String, pub direction: String, pub category: String, pub account: String }
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountBalance { pub name: String, pub balance_minor: i64 }
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LedgerSnapshot { pub transactions: Vec<LedgerEntry>, pub accounts: Vec<AccountBalance>, pub income_minor: i64, pub expense_minor: i64, pub net_minor: i64 }
const FINANCE_SCHEMA: &str = "CREATE TABLE finance_entries (id TEXT PRIMARY KEY, transaction_date TEXT NOT NULL, description TEXT NOT NULL, amount_minor INTEGER NOT NULL CHECK(amount_minor > 0), direction TEXT NOT NULL CHECK(direction IN ('income','expense')), category TEXT NOT NULL, account TEXT NOT NULL); CREATE INDEX finance_entries_date ON finance_entries(transaction_date DESC);";
pub struct Vault { connection: Connection }
impl Vault {
    pub fn demo() -> Result<Self, String> {
        let connection = Connection::open_in_memory().map_err(|e| e.to_string())?;
        connection.execute_batch(&format!("CREATE TABLE vault_metadata (version INTEGER NOT NULL); INSERT INTO vault_metadata VALUES (2); CREATE TABLE notes (id TEXT PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL, updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP); {FINANCE_SCHEMA} INSERT INTO finance_entries VALUES ('demo-income','2027-01-28','Example income',10000000,'income','Salary','Everyday account'), ('demo-expense','2027-01-27','Example groceries',350000,'expense','Groceries','Everyday account'); INSERT INTO notes(id,title,body) VALUES ('demo-note','Welcome to Zenvellia','This is a private, temporary demo. Create a vault to save your own notes and transactions.');")).map_err(|e| e.to_string())?;
        Ok(Self { connection })
    }
    pub fn open(path: &Path, password: &str, create: bool) -> Result<Self, String> {
        if password.len() < 12 || password.len() > 1024 || password.contains('\0') { return Err("Password must contain 12 to 1024 bytes and no null character".into()); }
        if create {
            if let Some(parent) = path.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
            fs::OpenOptions::new().write(true).create_new(true).open(path).map_err(|e| format!("Cannot create vault: {e}"))?;
        } else if !path.is_file() { return Err("No vault exists at this location".into()); }
        let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(|e| e.to_string())?;
        connection.pragma_update(None, "key", password).map_err(|_| "Unable to unlock vault".to_string())?;
        connection.pragma_update(None, "cipher_memory_security", "ON").map_err(|_| "Unable to configure vault".to_string())?;
        connection.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(())).map_err(|_| "Incorrect password or damaged vault".to_string())?;
        if create {
            connection.execute_batch(&format!("BEGIN IMMEDIATE; CREATE TABLE vault_metadata (version INTEGER NOT NULL); INSERT INTO vault_metadata VALUES (2); CREATE TABLE notes (id TEXT PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL, updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP); {FINANCE_SCHEMA} COMMIT;")).map_err(|e| format!("Cannot initialize vault: {e}"))?;
        } else {
            let version: i64 = connection.query_row("SELECT version FROM vault_metadata LIMIT 1", [], |r| r.get(0)).map_err(|_| "Invalid or incomplete vault".to_string())?;
            if version == 1 {
                backup_before_upgrade(&connection, path, password)?;
                connection.execute_batch(&format!("BEGIN IMMEDIATE; {FINANCE_SCHEMA} UPDATE vault_metadata SET version = 2 WHERE version = 1; COMMIT;")).map_err(|e| format!("Vault upgrade failed; the backup was kept: {e}"))?;
            } else if version != 2 { return Err("Unsupported vault version".into()); }
        }
        Ok(Self { connection })
    }
    pub fn list_notes(&self) -> Result<Vec<Note>, String> {
        let mut statement = self.connection.prepare("SELECT id,title,body,updated_at FROM notes ORDER BY updated_at DESC, id").map_err(|e| e.to_string())?;
        let notes = statement.query_map([], |r| Ok(Note { id:r.get(0)?, title:r.get(1)?, body:r.get(2)?, updated_at:r.get(3)? })).map_err(|e| e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e| e.to_string())?; Ok(notes)
    }
    pub fn verify(&self) -> Result<(), String> {
        verify_database(&self.connection)?;
        self.connection
            .prepare("SELECT id,title,body,updated_at FROM notes LIMIT 0")
            .and_then(|_| self.connection.prepare("SELECT id,transaction_date,description,amount_minor,direction,category,account FROM finance_entries LIMIT 0"))
            .map_err(|_| "Invalid or incomplete vault".to_string())?;
        Ok(())
    }

    pub fn export(&self, path: &Path, password: &str) -> Result<(), String> {
        if self.connection.path().is_none_or(str::is_empty) {
            return Err("Create or open a private vault to export data".into());
        }
        if !(12..=1024).contains(&password.len()) || password.contains('\0') {
            return Err("Password must contain 12 to 1024 bytes and no null character".into());
        }
        write_encrypted_backup(&self.connection, path, password)?;
        let snapshot = Self::open(path, password, false)?;
        snapshot.verify()
    }
    pub fn save_note(&mut self, id: &str, title: &str, body: &str) -> Result<(), String> {
        if id.is_empty() || id.len() > 128 || title.trim().is_empty() || title.len() > 500 || body.len() > 1_000_000 { return Err("Provide a title and a note under 1 MB".into()); }
        self.connection.execute("INSERT INTO notes(id,title,body) VALUES (?1,?2,?3) ON CONFLICT(id) DO UPDATE SET title=excluded.title,body=excluded.body,updated_at=CURRENT_TIMESTAMP", params![id,title.trim(),body]).map_err(|e| e.to_string())?; Ok(())
    }
    pub fn delete_note(&mut self, id: &str) -> Result<(), String> { self.connection.execute("DELETE FROM notes WHERE id=?1", [id]).map_err(|e| e.to_string())?; Ok(()) }
    pub fn save_entry(&mut self, input: LedgerInput) -> Result<(), String> {
        if input.id.is_empty() || input.id.len() > 128 || input.description.trim().is_empty() || input.description.len() > 500 || input.account.trim().is_empty() || input.account.len() > 200 || input.category.trim().is_empty() || input.category.len() > 200 { return Err("Provide a description, category and account".into()); }
        if !matches!(input.direction.as_str(), "income" | "expense") || chrono::NaiveDate::parse_from_str(&input.transaction_date, "%Y-%m-%d").is_err() || input.transaction_date.len() != 10 { return Err("Invalid transaction type or date".into()); }
        let minor = parse_amount(&input.amount)?;
        let transaction = self.connection.transaction().map_err(|e| e.to_string())?;
        transaction.execute("INSERT INTO finance_entries(id,transaction_date,description,amount_minor,direction,category,account) VALUES (?1,?2,?3,?4,?5,?6,?7) ON CONFLICT(id) DO UPDATE SET transaction_date=excluded.transaction_date,description=excluded.description,amount_minor=excluded.amount_minor,direction=excluded.direction,category=excluded.category,account=excluded.account", params![input.id,input.transaction_date,input.description.trim(),minor,input.direction,input.category.trim(),input.account.trim()]).map_err(|e| e.to_string())?;
        let total: i64 = transaction.query_row("SELECT COALESCE(SUM(amount_minor),0) FROM finance_entries", [], |r| r.get(0)).map_err(|e| e.to_string())?;
        if total > 100_000_000_000_000 { return Err("Ledger total exceeds the supported range".into()); }
        transaction.commit().map_err(|e| e.to_string())?;
        Ok(())
    }
    pub fn delete_entry(&mut self, id: &str) -> Result<(), String> { self.connection.execute("DELETE FROM finance_entries WHERE id=?1", [id]).map_err(|e| e.to_string())?; Ok(()) }
    pub fn ledger(&self) -> Result<LedgerSnapshot, String> {
        let mut statement = self.connection.prepare("SELECT id,transaction_date,description,amount_minor,direction,category,account FROM finance_entries ORDER BY transaction_date DESC, rowid DESC").map_err(|e| e.to_string())?;
        let transactions = statement.query_map([], |r| Ok(LedgerEntry { id:r.get(0)?, transaction_date:r.get(1)?, description:r.get(2)?, amount_minor:r.get(3)?, direction:r.get(4)?, category:r.get(5)?, account:r.get(6)? })).map_err(|e| e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e| e.to_string())?;
        let (income_minor, expense_minor) = self.connection.query_row("SELECT COALESCE(SUM(CASE WHEN direction='income' THEN amount_minor ELSE 0 END),0), COALESCE(SUM(CASE WHEN direction='expense' THEN amount_minor ELSE 0 END),0) FROM finance_entries", [], |r| Ok((r.get(0)?,r.get(1)?))).map_err(|e| e.to_string())?;
        let mut accounts_stmt = self.connection.prepare("SELECT account,SUM(CASE WHEN direction='income' THEN amount_minor ELSE -amount_minor END) FROM finance_entries GROUP BY account ORDER BY account").map_err(|e| e.to_string())?;
        let accounts = accounts_stmt.query_map([], |r| Ok(AccountBalance { name:r.get(0)?, balance_minor:r.get(1)? })).map_err(|e| e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e| e.to_string())?;
        Ok(LedgerSnapshot { transactions, accounts, income_minor, expense_minor, net_minor: income_minor - expense_minor })
    }
}

fn parse_amount(amount: &str) -> Result<i64, String> {
    let amount = amount.trim(); let mut parts = amount.split('.');
    let whole = parts.next().unwrap_or(""); let fraction = parts.next();
    if whole.is_empty() || !whole.bytes().all(|b| b.is_ascii_digit()) || parts.next().is_some() { return Err("Enter a valid positive amount with up to two decimal places".into()); }
    let decimals = match fraction { None => 0, Some(f) if !f.is_empty() && f.len() <= 2 && f.bytes().all(|b| b.is_ascii_digit()) => { let n: i64 = f.parse().map_err(|_| "Invalid amount")?; if f.len() == 1 { n * 10 } else { n } }, _ => return Err("Enter up to two decimal places".into()) };
    let whole: i64 = whole.parse().map_err(|_| "Amount is too large")?;
    let minor = whole.checked_mul(100).and_then(|n| n.checked_add(decimals)).ok_or("Amount is too large")?;
    if minor <= 0 || minor > 100_000_000_000_000 { return Err("Amount must be positive and within the supported range".into()); } Ok(minor)
}

fn backup_before_upgrade(source: &Connection, path: &Path, password: &str) -> Result<(), String> {
    let mut name = path.as_os_str().to_os_string(); name.push(format!(".before-v2-{}.backup", chrono::Utc::now().timestamp_millis())); let backup_path = std::path::PathBuf::from(name);
    fs::OpenOptions::new().write(true).create_new(true).open(&backup_path).map_err(|e| format!("Could not create backup: {e}"))?;
    if let Err(error) = write_encrypted_backup(source, &backup_path, password) {
        let _ = fs::remove_file(&backup_path);
        return Err(error);
    }
    Ok(())
}

fn write_encrypted_backup(source: &Connection, path: &Path, password: &str) -> Result<(), String> {
    let mut destination = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE).map_err(|e| format!("Could not open backup: {e}"))?;
    destination.pragma_update(None, "key", password).map_err(|e| format!("Could not secure backup: {e}"))?;
    { let backup = rusqlite::backup::Backup::new(source, &mut destination).map_err(|e| format!("Could not start backup: {e}"))?;
      if backup.step(-1).map_err(|e| format!("Could not write backup: {e}"))? != rusqlite::backup::StepResult::Done { return Err("Vault is busy; close other copies and retry".into()); } }
    verify_database(&destination)?;
    drop(destination);
    fs::OpenOptions::new().write(true).open(path).and_then(|f| f.sync_all()).map_err(|e| format!("Could not sync backup: {e}"))?;
    Ok(())
}

fn verify_database(connection: &Connection) -> Result<(), String> {
    let result: String = connection
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|e| format!("Vault verification failed: {e}"))?;
    if result != "ok" {
        return Err("Vault integrity check failed".into());
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn backup_is_independent_and_unlocks_with_its_own_password() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source");
        let backup = tempfile::NamedTempFile::new_in(dir.path()).unwrap().into_temp_path();
        let mut vault = Vault::open(&source, "source passphrase", true).unwrap();
        vault.save_note("note", "Title", "Original content").unwrap();
        vault.save_entry(LedgerInput {
            id: "entry".into(), transaction_date: "2027-03-01".into(),
            description: "Lunch".into(), amount: "21.05".into(),
            direction: "expense".into(), category: "Food".into(), account: "Cash".into(),
        }).unwrap();
        vault.export(&backup, "backup passphrase").unwrap();
        vault.delete_note("note").unwrap();
        assert!(Vault::open(&backup, "source passphrase", false).is_err());
        let restored = Vault::open(&backup, "backup passphrase", false).unwrap();
        assert_eq!(restored.list_notes().unwrap()[0].body, "Original content");
        assert_eq!(restored.ledger().unwrap().expense_minor, 2105);
    }
    #[test]
    fn encrypted_notes_survive_reopen_and_reject_wrong_password() {
        let dir = tempfile::tempdir().unwrap(); let path = dir.path().join("vault.db");
        let mut vault = Vault::open(&path, "correct horse battery", true).unwrap();
        vault.save_note("1", "Private", "A secret note").unwrap(); drop(vault);
        assert!(Vault::open(&path, "incorrect password", false).is_err());
        assert!(!fs::read(&path).unwrap().windows(13).any(|w| w == b"A secret note"));
        let vault = Vault::open(&path, "correct horse battery", false).unwrap();
        assert_eq!(vault.list_notes().unwrap()[0].body, "A secret note");
        assert!(Vault::open(&path, "correct horse battery", true).is_err());
        drop(vault);
        let moved = dir.path().join("copied.nook");
        fs::copy(&path, &moved).unwrap();
        let copied = Vault::open(&moved, "correct horse battery", false).unwrap();
        assert_eq!(copied.list_notes().unwrap()[0].body, "A secret note");
    }
    #[test]
    fn ledger_persists_exact_amounts_and_rejects_invalid_input() {
        let dir = tempfile::tempdir().unwrap(); let path = dir.path().join("vault.nook");
        let mut vault = Vault::open(&path, "correct horse battery", true).unwrap();
        let entry = |amount: &str| LedgerInput { id:"1".into(), transaction_date:"2027-02-01".into(), description:"Lunch".into(), amount:amount.into(), direction:"expense".into(), category:"Food".into(), account:"Cash".into() };
        assert!(vault.save_entry(entry("1.234")).is_err());
        assert!(vault.save_entry(entry("1e3")).is_err());
        vault.save_entry(entry("123.45")).unwrap(); drop(vault);
        let mut reopened = Vault::open(&path, "correct horse battery", false).unwrap();
        let ledger = reopened.ledger().unwrap();
        assert_eq!(ledger.expense_minor, 12345); assert_eq!(ledger.accounts[0].balance_minor, -12345);
        assert!(reopened.save_entry(entry("1.234")).is_err());
        assert_eq!(reopened.ledger().unwrap().expense_minor, 12345);
        reopened.save_entry(entry("70.01")).unwrap(); assert_eq!(reopened.ledger().unwrap().transactions.len(), 1); assert_eq!(reopened.ledger().unwrap().expense_minor, 7001);
        reopened.delete_entry("1").unwrap(); assert_eq!(reopened.ledger().unwrap().expense_minor, 0);
    }
    #[test]
    fn demo_data_is_temporary_and_separate_from_private_vaults() {
        let mut demo = Vault::demo().unwrap();
        assert_eq!(demo.ledger().unwrap().transactions.len(), 2);
        demo.delete_entry("demo-income").unwrap();
        drop(demo);
        assert_eq!(Vault::demo().unwrap().ledger().unwrap().transactions.len(), 2);
        let dir = tempfile::tempdir().unwrap();
        let private = Vault::open(&dir.path().join("private.nook"), "correct horse battery", true).unwrap();
        assert!(private.ledger().unwrap().transactions.is_empty());
    }
    #[test]
    fn upgrading_old_vault_preserves_notes_and_creates_encrypted_backup() {
        let dir = tempfile::tempdir().unwrap(); let path = dir.path().join("old.nook");
        let old = Connection::open(&path).unwrap(); old.pragma_update(None,"key","correct horse battery").unwrap();
        old.execute_batch("CREATE TABLE vault_metadata(version INTEGER NOT NULL); INSERT INTO vault_metadata VALUES(1); CREATE TABLE notes(id TEXT PRIMARY KEY,title TEXT NOT NULL,body TEXT NOT NULL,updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP); INSERT INTO notes(id,title,body) VALUES('1','Old','Private old note');").unwrap(); drop(old);
        assert!(Vault::open(&path, "incorrect password", false).is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
        let upgraded = Vault::open(&path, "correct horse battery", false).unwrap();
        assert_eq!(upgraded.list_notes().unwrap()[0].body, "Private old note"); assert!(upgraded.ledger().unwrap().transactions.is_empty());
        let backup = fs::read_dir(dir.path()).unwrap().map(|x| x.unwrap().path()).find(|p| p != &path).unwrap();
        assert!(!fs::read(&backup).unwrap().windows(16).any(|w| w == b"Private old note"));
        let old_backup = Connection::open(&backup).unwrap(); old_backup.pragma_update(None,"key","correct horse battery").unwrap();
        assert_eq!(old_backup.query_row("SELECT body FROM notes WHERE id='1'",[],|r| r.get::<_,String>(0)).unwrap(), "Private old note");
    }
}
