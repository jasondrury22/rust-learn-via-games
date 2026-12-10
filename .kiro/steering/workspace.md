---
inclusion: always
---

# Workspace rules

- Use one virtual Cargo workspace at the repo root. Never add a nested `[workspace]` table.
- List every member crate explicitly in `members`. Do not use globs such as `games/*/*`.
- `default-members` holds native crates only. WASM crates are built with `-p` and a target.
- Game and crate names must be original and trademark-safe. Do not reuse names or branding of existing commercial games.
- Package names are unique and prefixed with the game name, for example `star-barrage-core`. Never name a package plain `core`.
- Member crates inherit `version`, `edition`, `license` and `lints` from the workspace.
- Verification gate before finishing any change:
  1. `cargo fmt --check`
  2. `cargo clippy --all-targets -- -D warnings`
  3. `cargo test`