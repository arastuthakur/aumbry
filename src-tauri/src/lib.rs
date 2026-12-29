mod database;
mod vault;
use std::{path::PathBuf, sync::Mutex};
use tauri::{Manager, State};
use vault::{LedgerInput, LedgerSnapshot, Note, Vault};

enum Selection {
    File(PathBuf),
    #[cfg(target_os = "android")]
    Imported(tempfile::TempDir),
}

struct AppState {
    legacy_path: PathBuf,
    #[cfg(any(target_os = "android", target_os = "ios"))]
    mobile_vault_path: PathBuf,
    selected_path: Mutex<Option<Selection>>,
    vault: Mutex<Option<Vault>>,
}

#[tauri::command]
fn is_mobile() -> bool {
    cfg!(any(target_os = "android", target_os = "ios"))
}

#[tauri::command]
fn legacy_vault_exists(state: State<'_, AppState>) -> bool {
    previous_vault(&state).is_some()
}

fn previous_vault(state: &AppState) -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    if let Some(archive) = state.mobile_vault_path.parent()
        .and_then(|parent| std::fs::read_dir(parent).ok())
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().starts_with("previous-"))
        .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
        .max()
        .map(|(_, path)| path)
    {
        return Some(archive);
    }
    state.legacy_path.is_file().then(|| state.legacy_path.clone())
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
            *state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())? = Some(Selection::File(path));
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
        *state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())? = Some(Selection::File(path));
        Ok(Some(label))
    }
}

#[tauri::command]
fn select_legacy_vault(state: State<'_, AppState>) -> Result<String, String> {
    let path = previous_vault(&state).ok_or("No previous local vault was found")?;
    let label = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    #[cfg(target_os = "android")]
    {
        let parent = state.mobile_vault_path.parent().ok_or("Vault storage unavailable")?;
        let staging = tempfile::tempdir_in(parent).map_err(|e| e.to_string())?;
        std::fs::copy(&path, staging.path().join("import.vault")).map_err(|e| e.to_string())?;
        *state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())? =
            Some(Selection::Imported(staging));
    }
    #[cfg(not(target_os = "android"))]
    {
        *state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())? =
            Some(Selection::File(path));
    }
    Ok(label)
}

#[tauri::command]
fn unlock_vault(state: State<'_, AppState>, password: String, create: bool) -> Result<(), String> {
    let mut guard = state.vault.lock().map_err(|_| "Vault unavailable".to_string())?;
    if guard.is_some() {
        return Err("Vault is already unlocked".into());
    }
    let mut selected = state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())?;
    let vault = match selected.as_ref().ok_or("Choose a vault first")? {
        Selection::File(path) => Vault::open(path, &password, create)?,
        #[cfg(target_os = "android")]
        Selection::Imported(staging) => {
            if create { return Err("Use the password for the imported vault".into()); }
            restore_android_vault(&staging.path().join("import.vault"), &state.mobile_vault_path, &password)?
        }
    };
    *guard = Some(vault);
    *selected = None;
    Ok(())
}

#[cfg(any(target_os = "android", test))]
fn restore_android_vault(source: &std::path::Path, target: &std::path::Path, password: &str) -> Result<Vault, String> {
    use std::{fs, io};
    {
        let vault = Vault::open(source, password, false)?;
        vault.verify()?;
    }
    let parent = target.parent().ok_or("Vault storage unavailable")?;
    if target.exists() {
        let mut archive = tempfile::Builder::new().prefix("previous-").suffix(".aumbry").tempfile_in(parent)
            .map_err(|e| format!("Could not preserve the previous vault: {e}"))?;
        let mut old = fs::File::open(target).map_err(|e| format!("Could not read the previous vault: {e}"))?;
        io::copy(&mut old, &mut archive).and_then(|_| archive.as_file().sync_all())
            .map_err(|e| format!("Could not preserve the previous vault: {e}"))?;
        archive.keep().map_err(|e| format!("Could not retain the previous vault: {e}"))?;
    }
    fs::OpenOptions::new()
        .write(true)
        .open(source)
        .and_then(|file| file.sync_all())
        .map_err(|e| format!("Could not sync vault: {e}"))?;
    fs::rename(source, target).map_err(|e| format!("Could not install the restored vault: {e}"))?;
    Vault::open(target, password, false)
}

#[cfg(test)]
mod restore_tests {
    use super::*;

    #[test]
    fn restore_validates_before_replacing_an_active_vault() {
        let dir = tempfile::tempdir().unwrap();
        let active = dir.path().join("active.aumbry");
        let staged = dir.path().join("import.aumbry");
        let mut original = Vault::open(&active, "original password", true).unwrap();
        original.save_note("original", "Original", "Keep this").unwrap();
        drop(original);
        let mut incoming = Vault::open(&staged, "import password", true).unwrap();
        incoming.save_note("incoming", "Incoming", "Restore this").unwrap();
        drop(incoming);

        assert!(restore_android_vault(&staged, &active, "incorrect password").is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 2);
        let restored = restore_android_vault(&staged, &active, "import password").unwrap();
        assert_eq!(restored.list_notes().unwrap()[0].body, "Restore this");
        let previous = std::fs::read_dir(dir.path()).unwrap().filter_map(Result::ok)
            .map(|entry| entry.path()).find(|path| path != &active).unwrap();
        let old = Vault::open(&previous, "original password", false).unwrap();
        assert_eq!(old.list_notes().unwrap()[0].body, "Keep this");
    }
}

#[cfg(target_os = "android")]
#[tauri::command]
async fn import_vault(app: tauri::AppHandle, state: State<'_, AppState>) -> Result<bool, String> {
    let parent = state.mobile_vault_path.parent().ok_or("Vault storage unavailable")?;
    std::fs::create_dir_all(parent).map_err(|e| format!("Could not prepare vault storage: {e}"))?;
    let staging = tempfile::tempdir_in(parent).map_err(|e| format!("Could not stage the import: {e}"))?;
    if !android_files(&app, "importVault", staging.path().join("import.vault")).await? {
        return Ok(false);
    }
    *state.selected_path.lock().map_err(|_| "File selection unavailable".to_string())? =
        Some(Selection::Imported(staging));
    Ok(true)
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
fn import_vault() -> Result<bool, String> {
    Err("Use Open a vault to open a backup file on this device".into())
}

#[cfg(target_os = "android")]
async fn android_files(app: &tauri::AppHandle, operation: &'static str, path: PathBuf) -> Result<bool, String> {
    #[derive(serde::Deserialize)]
    struct ResultPayload { completed: bool }
    let plugin = app.state::<tauri::plugin::PluginHandle<tauri::Wry>>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        plugin.run_mobile_plugin::<ResultPayload>(operation, serde_json::json!({
            "path": path, "fileName": "Aumbry backup.aumbry"
        })).map(|result| result.completed).map_err(|e| e.to_string())
    }).await.map_err(|_| "Android document picker unavailable".to_string())?
}

#[tauri::command]
async fn export_vault(_app: tauri::AppHandle, state: State<'_, AppState>, password: String) -> Result<bool, String> {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let destination = tauri::async_runtime::spawn_blocking(|| {
            rfd::FileDialog::new()
                .add_filter("Aumbry vault", &["aumbry"])
                .set_file_name("Aumbry backup.aumbry")
                .save_file()
        }).await.map_err(|_| "Could not open the file picker".to_string())?;
        let Some(destination) = destination else { return Ok(false); };
        let parent = destination.parent().ok_or("Choose a backup location")?;
        let staging = tempfile::NamedTempFile::new_in(parent).map_err(|e| format!("Could not stage backup: {e}"))?.into_temp_path();
        write_snapshot(&state, &staging, &password)?;
        staging.persist_noclobber(&destination).map_err(|e| format!("Choose a new file name: {e}"))?;
        Ok(true)
    }
    #[cfg(target_os = "android")]
    {
        let cache = _app.path().app_cache_dir().map_err(|e| e.to_string())?;
        std::fs::create_dir_all(&cache).map_err(|e| format!("Could not prepare backup: {e}"))?;
        let staging = tempfile::NamedTempFile::new_in(cache)
            .map_err(|e| format!("Could not stage backup: {e}"))?.into_temp_path();
        write_snapshot(&state, &staging, &password)?;
        android_files(&_app, "exportVault", staging.to_path_buf()).await
    }
    #[cfg(target_os = "ios")]
    {
        let _ = (_app, state, password);
        Err("Vault export is unavailable on this platform".into())
    }
}

fn write_snapshot(state: &AppState, path: &std::path::Path, password: &str) -> Result<(), String> {
    let guard = state.vault.lock().map_err(|_| "Vault unavailable")?;
    guard.as_ref().ok_or("Unlock your vault first")?.export(path, password)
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
    let builder = tauri::Builder::default();
    #[cfg(target_os = "android")]
    let builder = builder.plugin(tauri::plugin::Builder::<tauri::Wry>::new("vault-files")
        .setup(|app, api| {
            let handle = api.register_android_plugin("app.aumbry.bridge", "VaultFiles")?;
            app.manage(handle);
            Ok(())
        }).build());
    builder
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let legacy_path = data_dir.join("vault.sqlite3");
            #[cfg(target_os = "windows")]
            let legacy_path = if legacy_path.is_file() {
                legacy_path
            } else {
                app.path().data_dir()?.join("com.arthadesk.finance").join("vault.sqlite3")
            };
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
            import_vault,
            export_vault,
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
