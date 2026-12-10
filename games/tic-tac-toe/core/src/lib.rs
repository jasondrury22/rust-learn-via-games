//! Pure game logic for Tic-Tac-Toe. No UI, WASM or filesystem dependencies.
//!
//! [`Game`] holds the rules. [`layout`] holds the shared screen geometry so
//! every front end draws and hit-tests the board the same way.

mod game;
pub mod layout;

pub use game::{Board, Game, MoveError, Phase, Player};
