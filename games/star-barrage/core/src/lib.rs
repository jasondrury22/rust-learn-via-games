//! Pure game logic for Star Barrage. No UI, WASM or filesystem dependencies.
//!
//! The front ends feed [`Input`] and a time step into [`Game::tick`] and render
//! the result from [`Game::draw_commands`].

mod draw;
mod game;
mod input;
mod rng;

pub use draw::{Color, DrawCommand};
pub use game::{Game, Phase};
pub use input::Input;
pub use rng::Rng;

/// Playfield width in logical units.
pub const FIELD_W: f32 = 224.0;
/// Playfield height in logical units.
pub const FIELD_H: f32 = 256.0;
