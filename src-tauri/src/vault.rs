use rusqlite::{params, Connection, OpenFlags};
use serde::Serialize;
use std::{fs, path::Path};

#[derive(Serialize)]
pub struct Note { pub id: String, pub title: String, pub body: String, pub updated_at: String }
pub struct Vault { connection: Connection }
impl Vault {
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
            connection.execute_batch("BEGIN IMMEDIATE; CREATE TABLE vault_metadata (version INTEGER NOT NULL); INSERT INTO vault_metadata VALUES (1); CREATE TABLE notes (id TEXT PRIMARY KEY, title TEXT NOT NULL, body TEXT NOT NULL, updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP); COMMIT;").map_err(|e| format!("Cannot initialize vault: {e}"))?;
        } else {
            let version: i64 = connection.query_row("SELECT version FROM vault_metadata LIMIT 1", [], |r| r.get(0)).map_err(|_| "Invalid or incomplete vault".to_string())?;
            if version != 1 { return Err("Unsupported vault version".into()); }
        }
        Ok(Self { connection })
    }
    pub fn list_notes(&self) -> Result<Vec<Note>, String> {
        let mut statement = self.connection.prepare("SELECT id,title,body,updated_at FROM notes ORDER BY updated_at DESC, id").map_err(|e| e.to_string())?;
        let notes = statement.query_map([], |r| Ok(Note { id:r.get(0)?, title:r.get(1)?, body:r.get(2)?, updated_at:r.get(3)? })).map_err(|e| e.to_string())?.collect::<Result<Vec<_>,_>>().map_err(|e| e.to_string())?; Ok(notes)
    }
    pub fn save_note(&mut self, id: &str, title: &str, body: &str) -> Result<(), String> {
        if id.is_empty() || id.len() > 128 || title.trim().is_empty() || title.len() > 500 || body.len() > 1_000_000 { return Err("Provide a title and a note under 1 MB".into()); }
        self.connection.execute("INSERT INTO notes(id,title,body) VALUES (?1,?2,?3) ON CONFLICT(id) DO UPDATE SET title=excluded.title,body=excluded.body,updated_at=CURRENT_TIMESTAMP", params![id,title.trim(),body]).map_err(|e| e.to_string())?; Ok(())
    }
    pub fn delete_note(&mut self, id: &str) -> Result<(), String> { self.connection.execute("DELETE FROM notes WHERE id=?1", [id]).map_err(|e| e.to_string())?; Ok(()) }
}
#[cfg(test)]
mod tests {
    use super::*;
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
}
