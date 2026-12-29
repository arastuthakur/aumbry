# Aumbry

Aumbry (formerly Nook) is an early preview for private notes and personal finance. It is local-first and built with Tauri, Rust, React and SQLCipher.

**Preview status:** Explore a temporary demo without creating a vault, or create a password-protected local vault for notes and basic income/expense entries. Private entries are saved in that vault. Account totals show recorded movement only; opening balances, transfers, credit cards, loans, budgets and reports are not yet supported. Do not rely on this preview as a complete financial record. It has not undergone an independent security audit.

## Portable vault

Create a vault at a location you choose (default extension `.aumbry`) or open an existing `.aumbry` or legacy `.nook` vault file on the welcome screen. Save your work and lock or close Aumbry before copying the vault file. To open it on another PC, copy the file and use Aumbry with the same password. Keep independent backups. There is no password recovery.

On Android, the encrypted vault is stored inside the app's private on-device storage (`aumbry.aumbry`).

SQLCipher uses AES-256, authenticated database pages and password-based key derivation. Password quality matters. This preview does not implement a post-quantum public-key exchange and is not certified quantum-proof.

Existing local vaults can be opened using **Open my previous local vault**. Before upgrading an older vault for the ledger, Aumbry creates an encrypted backup beside it with a `.before-v2-*.backup` suffix. Keep that backup and your password safe; the legacy vault is not moved or deleted automatically.

## Running the Windows preview

Download the Windows x64 preview ZIP from the release, extract it, and open `Aumbry.exe`. The ZIP includes a `README.txt`. Node.js and Rust are not needed to run it; Microsoft Edge WebView2 Runtime is required. The executable is not an installer or a production release.

## Building the Android release APK

The `.github/workflows/android-apk.yml` workflow builds signed Android release APKs (`arm64-v8a` by default, or split APKs for `aarch64`, `armv7`, and `x86_64`) using Tauri v2 Android and GitHub Actions.

Add these four repository secrets under **Settings → Secrets and variables → Actions** before pushing a `v*` tag or running the workflow manually:

- `ANDROID_KEYSTORE_BASE64`: Base64-encoded contents of your `.p12` / `.jks` release keystore
- `ANDROID_STORE_PASSWORD`: Keystore password
- `ANDROID_KEY_ALIAS`: Signing key alias (for example `aumbry`)
- `ANDROID_KEY_PASSWORD`: Signing key password

Never commit keystore files, passwords, `keystore.properties`, or `android-signing/`. Keep an offline backup of your release keystore and passwords so future APK updates can install over existing versions.

For a quick preview test before adding secrets, you can run the **Android APK release** workflow manually with `allow_debug_sign` checked.

## Development

Prerequisites (Windows x64): Node.js, Rust and the Visual Studio C++ build tools. Building bundled SQLCipher/OpenSSL also requires a native Windows Perl installation and `nmake`.

```powershell
npm ci
npm run build
cd src-tauri
cargo test --locked
```

The standalone Windows preview can be built from the project root with `npm run tauri -- build --no-bundle`. Never commit vault files, backups, signing keys, personal financial records, environment files or credentials.

The Windows GitHub Actions workflow builds the frontend, runs the Rust tests, and produces a temporary unsigned preview executable. Its checks do not establish production readiness or replace clean-machine and security testing.
