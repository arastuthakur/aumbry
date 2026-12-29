# Aumbry

Aumbry is a personal workspace for notes and everyday income and expenses. It runs offline and keeps your work in a password-protected vault you can back up and carry between Android and Windows.

**Current release · 0.3.0 preview** · [Downloads](#downloads) · [Back up and restore](#back-up-and-restore) · [Build from source](#build-from-source)

## Downloads

| Platform | Download | Requirements |
| --- | --- | --- |
| Android ARM64 | [0.3.0 APK for most Android phones](https://github.com/arastuthakur/aumbry/releases/download/v0.3.0/Aumbry-0.3.0-arm64-v8a-preview.apk) | Android 7 or later on an ARM64 device |
| Android x86_64 | [0.3.0 APK for x86_64 devices and emulators](https://github.com/arastuthakur/aumbry/releases/download/v0.3.0/Aumbry-0.3.0-x86_64-preview.apk) | Android 7 or later on an x86_64 device |
| Windows x64 | [Windows checks and build artifacts](https://github.com/arastuthakur/aumbry/actions/workflows/ci.yml) | Windows x64 with [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/) |

The Android APKs are signed and published on [GitHub Releases](https://github.com/arastuthakur/aumbry/releases/tag/v0.3.0). If your current Android vault is in the earlier signed Aumbry preview, install the new APK over your existing app. Uninstalling or clearing app data removes its private storage. APKs labeled **test** use a separate app ID and have a separate vault.

Windows builds are unsigned portable ZIPs distributed through GitHub Actions. Sign in to GitHub, open a successful **Windows checks** run for the version you want, and download **aumbry-windows-x64-preview** under **Artifacts**. Extract the ZIP and run `Aumbry.exe`. Artifacts expire after seven days. An expired build can be rebuilt from source. Node.js and Rust are only needed to build the app. [GitHub artifact download guide](https://docs.github.com/en/actions/how-tos/manage-workflow-runs/download-workflow-artifacts)

## Getting started

1. Choose **Explore the demo** to try the app with sample data. Demo changes are discarded when you leave.
2. Choose **Create a vault** on Windows or **Create my vault** on Android. Windows lets you choose the file location. Android keeps the active vault in private app storage.
3. Use **Notes** to save your writing or **Transactions** to record income and expenses. Choose **Lock vault** when you are finished.

The preview supports notes, basic transaction tracking, and a dashboard based on recorded entries. Account activity shows recorded money in and out. It does not show bank balances. Opening balances, transfers, credit cards, loans, budgets, and financial reports are outside the current release.

## Back up and restore

1. With a private vault unlocked, go to **Settings → Export encrypted backup**. Choose a backup password and save the file somewhere you can access independently of the app.
2. On **Android**, lock the active vault and choose **Restore from an encrypted file**. Select the backup and enter its password. The app verifies the file before making it active. If a vault already exists on the device, the previous encrypted vault is kept and can be recovered through **Open my previous local vault**. Imports support files up to 512 MB.
3. On **Windows**, choose **Open a vault** and select the backup. Earlier `.nook` vaults are supported alongside `.aumbry` files. **Open my previous local vault** also looks for the former default Windows vault.

Each export is a snapshot with its own password. Later edits on one device do not appear on the other. Export a fresh backup before uninstalling, clearing app data, or replacing a device. Keep the backup password separately, as Aumbry has no password recovery.

## Privacy and release status

Aumbry uses SQLCipher for encrypted vault storage and does not require an account or cloud service. Android automatic backup is disabled for vault storage. When you export, choose where the backup is saved through the system file picker.

The Windows test suite covers vault encryption, backup and restore, legacy migration, and integer money calculations. Android CI checks the APK signature, package metadata, and offline launch in an emulator. Physical phone upgrades and a full Windows–Android vault transfer still need device testing. The preview has not undergone an independent security audit.

## Build from source

Use Node.js 24 and Rust 1.94.0 to match CI. The frontend uses React and TypeScript. The desktop shell is Tauri 2, with Rust commands and a SQLCipher database.

### Windows

Install Visual Studio C++ Build Tools, the WebView2 Runtime, and native Windows Perl for the bundled OpenSSL build. See the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```powershell
npm ci
npm run build
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm run tauri -- build --no-bundle
```

The portable executable is written to `src-tauri/target/release/Aumbry.exe`.

### Android

Install JDK 17, Python 3, the Android SDK and NDK, and the Rust target for your device or emulator. The [Android workflow](.github/workflows/android-apk.yml) lists the CI toolchain versions.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
npm ci
npm run tauri -- android init --ci --skip-targets-install
python3 src-tauri/android/prepare.py
npm run tauri -- android dev
```

Run `prepare.py` again after regenerating the Android project. It installs the native file picker bridge and applies the Android backup exclusions.

### Publish an Android preview

Keep the versions in `package.json`, `package-lock.json`, `src-tauri/Cargo.toml`, `src-tauri/Cargo.lock`, and `src-tauri/tauri.conf.json` in sync. Update the versioned download links above when publishing a new preview. A matching version tag, such as `v0.3.0` for version `0.3.0`, triggers the [Android release workflow](.github/workflows/android-apk.yml).

The workflow verifies and installs the APK before publishing a prerelease. It needs the existing `ANDROID_KEYSTORE_BASE64`, `ANDROID_STORE_PASSWORD`, `ANDROID_KEY_ALIAS`, and `ANDROID_KEY_PASSWORD` repository secrets. Keep the signing key outside the repository and retain a secure copy so existing installs can update.

## Support and license

Report bugs through [GitHub Issues](https://github.com/arastuthakur/aumbry/issues). Include the app version, operating system, and steps to reproduce with sample data. Keep vaults, passwords, signing keys, and financial records out of public reports.

Aumbry's source code is available under the [MIT License](LICENSE).
