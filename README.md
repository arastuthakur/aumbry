# Zenvellia

Zenvellia is an offline workspace for notes and personal finance, formerly called Aumbry and Nook. The preview includes a temporary demo, an encrypted vault, notes, and basic income and expense tracking. Account totals show recorded movement. Transfers, opening balances, credit cards, loans, budgets, and reports are still outside this preview.

## Install

Download a matching APK from the repository's Releases page. Choose `arm64-v8a` for compatible Android phones or `x86_64` for compatible devices and emulators. The minimum Android version is 7. APKs labeled **test** use a separate app ID and are intended for temporary testing. APKs labeled **preview** use the existing release app ID and require the same signing key as earlier releases for in-place updates.

On Windows, extract the Windows x64 preview ZIP and run `Zenvellia.exe`. Windows needs the Microsoft Edge WebView2 Runtime. The portable EXE does not need Node.js or Rust.

## Move or restore a vault

1. In a private vault, open **Settings → Export encrypted backup** and choose a password for the backup file. Keep the file and its password.
2. On Android, lock the active vault and choose **Restore from an encrypted file**. Choose the file and enter its password. If you already have a vault, the previous encrypted file stays on the device and is available via **Open my previous local vault**. Import accepts files up to 512 MB.
3. On Windows, choose **Open a vault** and select the encrypted file. The app opens `.zenvellia`, `.aumbry`, and `.nook` vault files. **Open my previous local vault** also looks for the old default Windows vault.

An exported backup is a separate snapshot with the password you chose during export. Changes on one device do not sync to the other. Keep your own backup before uninstalling or clearing app data. Android automatic backup excludes the vault. There is no password recovery. This preview has not undergone an independent security audit.

SQLCipher encrypts the vault with AES-256 and authenticates its database pages. The app uses password-based key derivation and does not implement a post-quantum public-key exchange.

## Build

On Windows, install Node.js, Rust, Visual Studio C++ Build Tools, and native Windows Perl for the bundled OpenSSL build.

```powershell
npm ci
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri -- build --no-bundle
```

For an Android build, install the JDK, Android SDK/NDK, and Rust mobile targets from the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/). The native document picker and backup settings are applied after generating the Android project.

```sh
npm ci
npm run tauri -- android init --ci --skip-targets-install
python3 src-tauri/android/prepare.py
npm run tauri -- android dev
```

The Android workflow creates an isolated test package for branch and pull request builds. A version tag matching the app version builds with the release key and publishes a GitHub prerelease after package verification and an offline emulator smoke test. Release signing uses the existing `ANDROID_KEYSTORE_BASE64`, `ANDROID_STORE_PASSWORD`, `ANDROID_KEY_ALIAS`, and `ANDROID_KEY_PASSWORD` secrets. Keep the signing key and credentials outside the repository.
