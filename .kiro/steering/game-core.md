---
inclusion: fileMatch
fileMatchPattern: "games/*/core/**/*.rs"
---

# Game core crate rules

- `core` crates have no UI, windowing, WASM or OS-filesystem dependencies (no `macroquad`, `wasm-bindgen`, `web-sys`, `std::fs`).
- No `.unwrap()` or `.expect()` in non-test code.
- Updates are deterministic: take an explicit `dt: f32` and an explicit RNG seed. Do not read clocks or global randomness.
- Define typed domain errors with `thiserror`. Do not use `String` or `Box<dyn Error>` as error types.