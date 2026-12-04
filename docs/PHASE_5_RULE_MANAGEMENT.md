# Phase 5 — Rule management

## Implemented

- Desktop UI can create, edit, enable/disable and delete rules.
- Supported targets: process name, executable path, Explorer folder path and browser hostname.
- Rule creation and replacement use `Rule::new` validation and core commands.
- Core commands reject duplicate IDs, reject edits to missing rules, and avoid revision increments for no-op enable/disable requests.
- Rule IDs are assigned from the current in-memory maximum and checked for integer exhaustion.
- Core tests cover replacement, enable/disable and no-op revision behavior.
- On Windows, the app loads persisted rules after successful PIN authentication.
- Rule create, edit, enable/disable and delete operations are persisted through the authenticated encrypted configuration session before the core state is updated.

## Current behavior and limitations

- Rules are persisted in the encrypted configuration on Windows. On non-Windows targets, rule edits remain in memory only.
- `Block` and `Notify` are currently policy labels. A match is informational; no process is suspended or terminated, no folder access is denied, and no browser navigation is blocked.
- Rule conflict guidance and richer validation feedback remain limited.
- The UI and Windows monitoring adapters still require compilation and runtime validation on supported Windows versions.

## Next work

1. Add rule conflict/duplicate-target guidance and richer validation feedback.
2. Add durable event history and notification delivery.
3. Implement enforcement only after explicit security design, threat-model review, and platform-specific testing.

## Validation

The source includes tests, but no successful Cargo build, formatting, Clippy or test run is recorded for the current repository head.
