# Nook

Nook is an early Windows desktop preview for private notes and personal finance. It is local-first and built with Tauri, Rust, React and SQLite.

**Preview status:** Explore a temporary demo without creating a vault, or create a password-protected local vault for notes and basic income/expense entries. Private entries are saved in that vault. Account totals show recorded movement only; opening balances, transfers, credit cards, loans, budgets and reports are not yet supported. Do not rely on this preview as a complete financial record. It has not undergone an independent security audit.

## Portable vault

Create a vault at a location you choose or open an existing one on the welcome screen. Save your work and lock or close Nook before copying the vault file. To open it on another Windows PC, copy the file and use Nook with the same password. Keep independent backups. There is no password recovery.

SQLCipher uses AES-256, authenticated database pages and password-based key derivation. Password quality matters. This preview does not implement a post-quantum public-key exchange and is not certified quantum-proof.

Existing local vaults can be opened using **Open my previous local vault**. Before upgrading an older vault for the ledger, Nook creates an encrypted backup beside it with a `.before-v2-*.backup` suffix. Keep that backup and your password safe; the legacy vault is not moved or deleted automatically.

## Running the preview

Download the Windows x64 preview ZIP from the release, extract it, and open `Nook.exe`. The ZIP includes a `README.txt`. Node.js and Rust are not needed to run it; Microsoft Edge WebView2 Runtime is required. The executable is not an installer or a production release.

## Development

Prerequisites: Windows x64, Node.js, Rust and the Visual Studio C++ build tools. Building bundled SQLCipher/OpenSSL also requires a native Windows Perl installation and `nmake`.

```powershell
npm ci
npm run build
cd src-tauri
cargo test --locked
```

The standalone preview can be built from the project root with `npm run tauri -- build --no-bundle`. Never commit vault files, backups, personal financial records, environment files or credentials.

The Windows GitHub Actions workflow builds the frontend, runs the Rust tests, and produces a temporary unsigned preview executable. Its checks do not establish production readiness or replace clean-machine and security testing.
