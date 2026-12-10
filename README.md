# Rust Game Projects

A monorepo of small games written in Rust, built in a single virtual Cargo workspace.

## Layout

```
Cargo.toml                  # virtual workspace root
games/
  star-barrage/
    core/                   # star-barrage-core: pure game logic, no UI/OS deps
    desktop/                # star-barrage-desktop: macroquad window
    wasm/                   # star-barrage-wasm: wasm-bindgen browser build
  paddle-ball/
    core/                   # paddle-ball-core
    desktop/                # paddle-ball-desktop
    wasm/                   # paddle-ball-wasm
  tic-tac-toe/
    core/                   # tic-tac-toe-core
    desktop/                # tic-tac-toe-desktop
    wasm/                   # tic-tac-toe-wasm
.kiro/steering/             # Kiro steering rules
.github/workflows/ci.yml    # CI
```

Each game has up to three crates: `core` (logic), `desktop` (native), `wasm` (browser).
Workspace members are listed explicitly in the root `Cargo.toml`. `default-members` contains only
native crates, so `cargo test` and `cargo clippy` at the root skip WASM crates.

## Naming

Game and crate names are original and trademark-safe. Do not use names, characters, or branding of
existing commercial games. Package names are prefixed with the game name (for example
`star-barrage-core`), never a plain `core`.

## Prerequisites

- Rust stable (edition 2024, Rust 1.85 or newer)
- `rustup target add wasm32-unknown-unknown`
- [`wasm-pack`](https://rustwasm.github.io/wasm-pack/installer/) for browser builds
- Any static file server for the browser demo (for example `python -m http.server`)

## Common commands

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run -p star-barrage-desktop
cargo run -p paddle-ball-desktop
cargo check -p star-barrage-wasm --target wasm32-unknown-unknown
cargo check -p paddle-ball-wasm --target wasm32-unknown-unknown
cargo run -p tic-tac-toe-desktop
cargo check -p tic-tac-toe-wasm --target wasm32-unknown-unknown

# Browser build, then serve games/star-barrage/wasm/ and open index.html
wasm-pack build games/star-barrage/wasm --target web
python -m http.server -d games/star-barrage/wasm 8080
```

## License

MIT. See [LICENSE](LICENSE).