# Paddle Ball

A two-player paddle-and-ball game. Each player moves a paddle up and down their side of the screen to bounce a ball back and forth. A player who misses the ball gives the other player a point.

> **Status:** Playable on desktop and in the browser. Two players share one keyboard.

## Crates

| Crate | Path | Purpose |
| --- | --- | --- |
| `paddle-ball-core` | `core/` | Pure game logic. No UI, WASM or filesystem dependencies. |
| `paddle-ball-desktop` | `desktop/` | Native window built with `macroquad`. |
| `paddle-ball-wasm` | `wasm/` | Browser build using `wasm-bindgen`. |

## How to play

- Player 1 (left paddle): `W` moves up, `S` moves down.
- Player 2 (right paddle): `Up` and `Down` arrow keys.
- Bounce the ball past your opponent's paddle to score. The ball speeds up with each hit, and the bounce angle depends on where it strikes the paddle.
- The first player to reach 11 points wins. Press any key to restart.
- `Esc` quits the desktop build.

## Build and run

Run all commands from the repository root. See the root [README](../../README.md) for prerequisites.

### Desktop

```sh
cargo run -p paddle-ball-desktop
```

### Browser

```sh
rustup target add wasm32-unknown-unknown
wasm-pack build games/paddle-ball/wasm --target web
python -m http.server -d games/paddle-ball/wasm 8080
```

Then open <http://localhost:8080/>. `wasm-pack` writes its output to `wasm/pkg/`, which is git-ignored.

### Test

```sh
cargo test -p paddle-ball-core
cargo check -p paddle-ball-wasm --target wasm32-unknown-unknown
```
