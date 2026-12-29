mod database;
mod vault;
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};
use vault::{LedgerInput, LedgerSnapshot, Note, Vault};

struct AppState {
    legacy_path: PathBuf,
    #[cfg(any(target_os = "android", target_os = "ios"))]
    mobile_vault_path: PathBuf,
    selected_path: Mutex<Option<PathBuf>>,
    vault: Mutex<Option<Vault>>,
}

#[tauri::command]
fn is_mobile() -> bool {
    cfg!(any(target_os = "android", target_os = "ios"))
}

#[tauri::command]
fn legacy_vault_exists(state: State<'_, AppState>) -> bool {
    state.legacy_path.is_file()
}

#[tauri::command]
async fn choose_vault(state: State<'_, AppState>, create: bool) -> Result<Option<String>, String> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let selected = tauri::async_runtime::spawn_blocking(move || {
            let dialog = rfd::FileDialog::new().add_filter("Aumbry vault", &["aumbry", "nook", "sqlite3", "db"]);
            if create {
                dialog.set_file_name("My Aumbry.aumbry").save_file()
            } else {
                dialog.pick_file()
            }
        })
        .await
        .map_err(|_| "Could not open the file picker".to_string())?;
        if let Some(path) = selected {
            let label = path.to_string_lossy().into_owned();
            *state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())? = Some(path);
            Ok(Some(label))
        } else {
            Ok(None)
        }
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let path = if create {
            if state.mobile_vault_path.is_file() {
                return Err("An encrypted vault already exists on this device. Tap Open my vault to unlock it.".into());
            }
            state.mobile_vault_path.clone()
        } else if state.mobile_vault_path.is_file() {
            state.mobile_vault_path.clone()
        } else if state.legacy_path.is_file() {
            state.legacy_path.clone()
        } else {
            return Err("No vault exists on this device yet. Tap Create my vault to get started.".into());
        };
        let label = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "aumbry.aumbry".into());
        *state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())? = Some(path);
        Ok(Some(label))
    }
}

#[tauri::command]
fn select_legacy_vault(state: State<'_, AppState>) -> Result<String, String> {
    if !state.legacy_path.is_file() {
        return Err("No previous local vault was found".into());
    }
    *state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())? = Some(state.legacy_path.clone());
    Ok(state.legacy_path.to_string_lossy().into_owned())
}

#[tauri::command]
fn unlock_vault(state: State<'_, AppState>, password: String, create: bool) -> Result<(), String> {
    let mut guard = state.vault.lock().map_err(|_| "Vault unavailable".to_string())?;
    if guard.is_some() {
        return Err("Vault is already unlocked".into());
    }
    let selected = state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())?;
    let path = selected.as_ref().ok_or("Choose a vault file first".to_string())?;
    *guard = Some(Vault::open(path, &password, create)?);
    Ok(())
}

#[tauri::command]
fn lock_vault(state: State<'_, AppState>) -> Result<(), String> {
    *state.vault.lock().map_err(|_| "Vault unavailable".to_string())? = None;
    Ok(())
}

#[tauri::command]
fn start_demo(state: State<'_, AppState>) -> Result<(), String> {
    let mut guard = state.vault.lock().map_err(|_| "Vault unavailable".to_string())?;
    if guard.is_some() {
        return Err("Close the current vault first".into());
    }
    *guard = Some(Vault::demo()?);
    Ok(())
}

#[tauri::command]
fn list_notes(state: State<'_, AppState>) -> Result<Vec<Note>, String> {
    state.vault.lock().map_err(|_| "Vault unavailable".to_string())?.as_ref().ok_or("Unlock your vault first".to_string())?.list_notes()
}

#[tauri::command]
fn save_note(state: State<'_, AppState>, id: String, title: String, body: String) -> Result<(), String> {
    state.vault.lock().map_err(|_| "Vault unavailable".to_string())?.as_mut().ok_or("Unlock your vault first".to_string())?.save_note(&id, &title, &body)
}

#[tauri::command]
fn delete_note(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.vault.lock().map_err(|_| "Vault unavailable".to_string())?.as_mut().ok_or("Unlock your vault first".to_string())?.delete_note(&id)
}

#[tauri::command]
fn ledger(state: State<'_, AppState>) -> Result<LedgerSnapshot, String> {
    state.vault.lock().map_err(|_| "Vault unavailable".to_string())?.as_ref().ok_or("Unlock your vault first".to_string())?.ledger()
}

#[tauri::command]
fn save_entry(state: State<'_, AppState>, entry: LedgerInput) -> Result<(), String> {
    state.vault.lock().map_err(|_| "Vault unavailable".to_string())?.as_mut().ok_or("Unlock your vault first".to_string())?.save_entry(entry)
}

#[tauri::command]
fn delete_entry(state: State<'_, AppState>, id: String) -> Result<(), String> {
    state.vault.lock().map_err(|_| "Vault unavailable".to_string())?.as_mut().ok_or("Unlock your vault first".to_string())?.delete_entry(&id)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let legacy_path = data_dir.join("vault.sqlite3");
            app.manage(AppState {
                legacy_path,
                #[cfg(any(target_os = "android", target_os = "ios"))]
                mobile_vault_path: data_dir.join("aumbry.aumbry"),
                selected_path: Mutex::new(None),
                vault: Mutex::new(None),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            is_mobile,
            legacy_vault_exists,
            choose_vault,
            select_legacy_vault,
            unlock_vault,
            lock_vault,
            start_demo,
            list_notes,
            save_note,
            delete_note,
            ledger,
            save_entry,
            delete_entry
        ])
        .run(tauri::generate_context!())
        .expect("error while running Aumbry");
}
