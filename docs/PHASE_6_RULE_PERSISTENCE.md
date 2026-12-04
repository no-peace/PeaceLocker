# Phase 6 — Rule persistence schema

## Implemented

- Added a typed `Vec<Rule>` to the encrypted `ConfigDocument`.
- Reuses the core rule model, including target kind, action, enabled state, label and stable ID.
- Bounds the collection to 2,048 records.
- Validates every rule with the core validator and rejects duplicate IDs.
- Marks the field with a serde default so existing schema-v1 documents without a `rules` field load as an empty rule list.
- Added storage tests for encrypted rule round-trip, old schema-v1 compatibility, duplicate IDs and invalid rule rejection.
- The Windows desktop application loads persisted rules after successful authentication.
- Rule mutations are saved through the authenticated session while preserving unrelated configuration fields.

## Current behavior and limitations

- Windows rule persistence is connected to the desktop UI. Non-Windows rule edits remain in memory only because the current authentication and key-protection workflow depends on Windows DPAPI.
- Corrupt or unavailable storage must be surfaced as an error; the application must not silently replace an existing configuration.
- Backup restoration is an explicit operation. It validates the backup and re-encrypts the recovered document with a fresh data-encryption key before replacing the primary file.
- Cross-process locking, explicit ACL/reparse-point hardening and stronger anti-rollback protection remain outstanding.

## Next work

1. Add cross-process coordination and safe storage locking.
2. Harden the per-user data directory and file handling on Windows.
3. Add recovery-code unlock/consumption and PIN-change workflows.
4. Add schema-upgrade and migration workflows as configuration fields evolve.

## Validation

Source changes and tests are committed, but no successful Rust compiler, Cargo test, formatting, Clippy or Windows runtime result is recorded for the current repository head. Do not treat tests as executed or passing.
