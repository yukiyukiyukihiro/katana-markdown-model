# Dependency update readiness (2026-12-29)

Issue: #46

## Updates

- `katana-ast-lint` 0.7.0 -> 0.7.1 (development only, published on crates.io)
- `thiserror` 2.0.24 -> 2.0.27
- `taiki-e/install-action` pinned release 2.91.10 -> 2.91.12 in the three CI workflows

No source migration is required for this compatible patch update. `Cargo.lock` was regenerated with the updated manifest.

## Verification

`just check` passed on the dependency-update branch, including formatting, file-length checks, Clippy with warnings denied, AST lint, 29 workspace tests, and OpenSpec validation.
