# Production readiness

Nook remains a preview. Do not remove the preview warning or publish a stable 1.0 release until the following work is complete and verified.

## Financial functionality

- Replace sample balances, charts and transactions with records stored in the encrypted vault.
- Implement and test account setup, transaction editing, transfers, shared credit limits, card payments, credit lines, loan principal and interest, budgets and reports.
- Validate monetary inputs and calculations on the Rust side using integer minor units. Verify transaction consistency and recovery from interrupted writes.

## Privacy and reliability

- Review the public repository's current files, history, release assets and commit metadata for personal data before changing its visibility.
- Review the vault design and implementation independently; verify backup, restore, corruption handling, migrations and recovery on real files. Protect existing vaults during upgrades.
- Exercise note editing, navigation, locking and window-close behavior on the desktop, including failure and interrupted-save cases.
- Verify file portability between separate Windows installations, and explain the password-loss and backup limitations clearly.

## Distribution

- Produce an optimized Windows x64 build and NSIS installer, including the correct app identity and version metadata.
- Validate installation, launch, upgrade, uninstall and data preservation on clean Windows 10 and Windows 11 systems, including WebView2 availability and offline use.
- Establish release checks, dependency review and a security reporting process. Decide whether to sign the executable and installer before public distribution.

The existing release is an unsigned debug preview. The three current Rust tests cover limited financial behavior and encrypted-vault reopening; they are not comprehensive production verification.
