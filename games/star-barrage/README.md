# Star Barrage

A single-player arcade shooter. Slide a cannon along the bottom of the screen and shoot a marching formation of raiders before they reach you.

> **Status:** Playable on desktop and in the browser.

## Crates

| Crate | Path | Purpose |
| --- | --- | --- |
| `star-barrage-core` | `core/` | Pure game logic. No UI, WASM or filesystem dependencies. |
| `star-barrage-desktop` | `desktop/` | Native window built with `macroquad`. |
| `star-barrage-wasm` | `wasm/` | Browser build using `wasm-bindgen`. |

## How to play

- `Left` / `Right` arrows move the cannon.
- `Space` fires. Only one of your shots can be in flight at a time.
- Shoot all 55 raiders to win. Raiders in higher rows score more (30, 20 or 10 points). The formation speeds up as raiders die.
- Raiders fire back, up to three shots at once. You have 3 lives and lose one per hit.
- Shields block shots from both sides and wear away cell by cell.
- You lose when your lives reach 0 or the formation reaches your cannon's row.
- `Enter` restarts after a win or loss. `Esc` quits the desktop build.

## Build and run

Run all commands from the repository root. See the root [README](../../README.md) for prerequisites.

### Desktop

```sh
cargo run -p star-barrage-desktop
```

### Browser

```sh
rustup target add wasm32-unknown-unknown
wasm-pack build games/star-barrage/wasm --target web
python -m http.server -d games/star-barrage/wasm 8080
```

Then open <http://localhost:8080/>. `wasm-pack` writes its output to `wasm/pkg/`, which is git-ignored.

### Test

```sh
cargo test -p star-barrage-core
cargo check -p star-barrage-wasm --target wasm32-unknown-unknown
```
