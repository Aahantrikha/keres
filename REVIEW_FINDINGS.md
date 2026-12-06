# Keres review findings and proposed fixes

Review target: `keres-rs/keres` at commit `3ad95930be3fa749fc3600ae34e4e56a970c7cbb` (checked out 4 December 2026). The accompanying branch contains proposed source changes for maintainer review. Compilation and regression-test execution remain pending.

## Project summary

Keres is a pre-1.0 Rust library for embedded encrypted file storage. It provides standalone encrypted file containers, a vault API, a CLI, and a Rust/Iced desktop client. The design includes authenticated encryption, password-derived keys, encrypted vault metadata, key rotation, recovery kits, and integrity verification. It is a storage component for local-first applications, not a hosted sync service.

## Findings addressed in the accompanying patch

1. **Vault snapshot size mismatch could make a vault unreadable.** The reader capped encrypted manifests at 64 MiB, while snapshot serialization could emit larger data. Writes could therefore commit an index that the same build could no longer load. The patch checks the serialized and encrypted snapshot bounds before commit, checks prospective catalog size before appending a mutation to the log, and rejects oversize reads instead of authenticating a truncated prefix. It adds boundary tests and verifies failed writes preserve existing state.
2. **Oversized keyslot configuration could be written but not reopened.** Config loading has a size cap but the write path lacked the matching check. The patch rejects oversized serialized configuration before replacing the current config and adds a preservation test.
3. **Desktop exports could overwrite existing files.** The desktop passed destination paths to replace-capable library routines. The patch stages file exports beside the destination and publishes them with no-clobber semantics. Directory restores use a fresh child directory and report its location if an error leaves partial output.
4. **Desktop accepted blank new passphrases.** Several desktop creation and credential-change flows accepted empty or whitespace-only values, while the CLI rejected empty credentials. The patch rejects blank new credentials consistently and retains exact existing credentials for unlock and decryption.
5. **Windows desktop could resolve its data directory differently from the CLI.** On the reviewed laptop `USERPROFILE` was set and `HOME` was absent. The CLI checked both variables, while the desktop fell back to its current directory. The patch checks `USERPROFILE`, keeps the explicit `KERES_HOME` override and legacy `.krypton` fallback, and preserves access to existing current-directory vaults. Resolver tests avoid mutating process environment variables.

## Further improvements for the maintainer to consider

- **Make filesystem durability claims precise across platforms.** The current directory-sync helper is a no-op on Windows and suppresses failures on Unix. Define the supported power-loss guarantees for the filesystems Keres supports, then add interruption and I/O-failure tests around initialization, migration, compaction, and rotation.
- **Preflight directory extraction across filesystem naming rules.** A vault created on a case-sensitive filesystem can contain names that collide on a case-insensitive Windows or macOS destination. Reject or explicitly resolve such collisions before extraction so one entry cannot silently replace another.
- **Complete the pre-1.0 assurance work.** The project roadmap already calls for an independent security audit, a stable format specification, crash-injection tests, and broader filesystem coverage. These deserve priority before a 1.0 compatibility promise because Keres stores encryption keys and irreversible vault operations alter recovery state.
- **Improve desktop operation feedback.** Move long encryption, verification, and rotation jobs off the UI event handler and provide progress and cancellation where the library can stop safely. Confirm destructive actions such as deletion and replacing a recovery kit.
- **Publish consistent provenance for all release artifacts.** The release workflow attests CLI binaries; consider applying equivalent attestations and a machine-readable dependency inventory to desktop artifacts as well.

## Validation and limits

The official v0.8.0 Windows binaries were hash-checked and exercised with disposable vault and file round trips, verification, rotation, and recovery. The desktop window was launched. These checks apply to the published binaries, not the patched source.

The patch adds source-level regression tests and passes `git diff --check`. The patched Rust workspace was not compiled or tested because the laptop's C: drive filled during toolchain setup, after which WSL remounted read-only and could not launch the Rust toolchain. Maintainers should run the repository CI matrix, including Windows, macOS, Linux, desktop tests, formatting, and Clippy, before accepting the changes.

This is an engineering review, not an independent cryptographic audit. The file-overwrite issue was observed during a disposable Windows directory-extraction test. Other findings are based on source inspection and environment checks. The remaining directory-name collision and power-loss durability items are recommendations, not fixes in this patch.
