# Nook

Nook is an early Windows desktop preview for private notes and personal finance. It is local-first and built with Tauri, Rust, React and SQLite.

**Preview status:** Personal notes can be saved in a password-protected, encrypted vault. Financial accounts, transactions, charts and reports are demonstration data; transaction edits are not saved. Do not rely on the finance screens for financial records. This project has not undergone an independent security audit.

## Portable vault

Create a vault at a location you choose or open an existing one on the welcome screen. Save your work and lock or close Nook before copying the vault file. To open it on another Windows PC, copy the file and use Nook with the same password. Keep independent backups. There is no password recovery.

SQLCipher uses AES-256, authenticated database pages and password-based key derivation. Password quality matters. This preview does not implement a post-quantum public-key exchange and is not certified quantum-proof.

Existing local vaults can be opened using **Open my previous local vault**. The legacy vault is not moved or deleted automatically.

## Running the preview

Use the Windows x64 preview executable from the release. Microsoft Edge WebView2 Runtime is required. The preview executable is a debug build, not an installer or a production release.

## Development

Prerequisites: Windows x64, Node.js, Rust and the Visual Studio C++ build tools. Building bundled SQLCipher/OpenSSL also requires a native Windows Perl installation and `nmake`.

```powershell
npm ci
npm run build
cd src-tauri
cargo test --locked
```

The standalone debug preview can be built from the project root with `npm run tauri -- build --debug --no-bundle`. Never commit vault files, backups, personal financial records, environment files or credentials.

The Windows GitHub Actions workflow builds the frontend, runs the Rust tests, and produces a temporary unsigned preview executable. Its checks do not establish production readiness or replace clean-machine and security testing.
