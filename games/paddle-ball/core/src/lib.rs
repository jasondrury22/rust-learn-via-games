//! Pure game logic for Paddle Ball. No UI, WASM or filesystem dependencies.
//!
//! The front ends feed [`Input`] and a time step into [`Game::tick`] and render
//! the result from [`Game::draw_commands`].

mod draw;
mod logic;
mod rng;

pub use draw::{Color, DrawCommand};
pub use logic::{
    BALL_SIZE, Ball, Dir, GameState, Input, PADDLE_HEIGHT, PADDLE_WIDTH, Paddle, Phase,
    RandomSource, Side, WINDOW_HEIGHT, WINDOW_WIDTH, is_suppressed,
};
pub use rng::Rng;

/// Upper bound on the simulated step, in seconds. Keeps the ball from
/// tunnelling through a paddle after a long frame.
pub const MAX_DT: f32 = 1.0 / 30.0;

/// A complete, deterministic game: state plus its seeded random source.
#[derive(Clone, Debug, PartialEq)]
pub struct Game {
    state: GameState,
    rng: Rng,
}

impl Game {
    /// Creates a new match. The same seed always produces the same serves.
    #[must_use]
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut state = logic::new_game();
        state.ball = logic::serve_ball(&mut rng);
        Game { state, rng }
    }

    /// Advances the game by `dt` seconds. `dt` is clamped to `[0, MAX_DT]`; NaN counts as 0.
    pub fn tick(&mut self, dt: f32, input: Input) {
        let dt = if dt.is_nan() {
            0.0
        } else {
            dt.clamp(0.0, MAX_DT)
        };
        logic::update(&mut self.state, input, dt, &mut self.rng);
    }

    /// Read-only view of the current state.
    #[must_use]
    pub fn state(&self) -> &GameState {
        &self.state
    }

    #[must_use]
    pub fn phase(&self) -> Phase {
        self.state.phase
    }

    /// Current score as `(left, right)`.
    #[must_use]
    pub fn scores(&self) -> (u32, u32) {
        (self.state.left_score, self.state.right_score)
    }

    /// Filled rectangles for the current frame, back to front: center line,
    /// paddles, then ball. Scores and overlays are drawn by the front end.
    #[must_use]
    pub fn draw_commands(&self) -> Vec<DrawCommand> {
        const LINE: Color = Color {
            r: 128,
            g: 128,
            b: 128,
        };
        const WHITE: Color = Color {
            r: 255,
            g: 255,
            b: 255,
        };
        let mut out = Vec::new();

        let dash = 20.0;
        let mut y = 0.0;
        while y < WINDOW_HEIGHT {
            out.push(DrawCommand {
                x: WINDOW_WIDTH / 2.0 - 2.0,
                y,
                w: 4.0,
                h: dash / 2.0,
                color: LINE,
            });
            y += dash;
        }

        for (side, paddle) in [
            (Side::Left, &self.state.left_paddle),
            (Side::Right, &self.state.right_paddle),
        ] {
            out.push(DrawCommand {
                x: logic::paddle_x(side),
                y: paddle.y,
                w: PADDLE_WIDTH,
                h: PADDLE_HEIGHT,
                color: WHITE,
            });
        }

        out.push(DrawCommand {
            x: self.state.ball.x,
            y: self.state.ball.y,
            w: BALL_SIZE,
            h: BALL_SIZE,
            color: WHITE,
        });
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn idle() -> Input {
        Input {
            left_dir: Dir::None,
            right_dir: Dir::None,
            any_key_just_pressed: false,
        }
    }

    #[test]
    fn new_game_starts_playing_at_zero_with_ball_served() {
        let g = Game::new(1);
        assert_eq!(g.phase(), Phase::Playing);
        assert_eq!(g.scores(), (0, 0));
        assert!(g.state().ball.vx != 0.0);
    }

    #[test]
    fn same_seed_same_play() {
        let mut a = Game::new(42);
        let mut b = Game::new(42);
        for _ in 0..600 {
            a.tick(0.016, idle());
            b.tick(0.016, idle());
        }
        assert_eq!(a, b);
    }

    #[test]
    fn dt_is_clamped_and_nan_is_zero() {
        let mut a = Game::new(1);
        let mut b = Game::new(1);
        a.tick(5.0, idle());
        b.tick(MAX_DT, idle());
        assert_eq!(a, b);

        let mut c = Game::new(1);
        c.tick(f32::NAN, idle());
        c.tick(-1.0, idle());
        assert_eq!(c, Game::new(1));
    }

    #[test]
    fn paddles_respond_to_input() {
        let mut g = Game::new(1);
        let y0 = g.state().left_paddle.y;
        let input = Input {
            left_dir: Dir::Up,
            ..idle()
        };
        g.tick(MAX_DT, input);
        assert!(g.state().left_paddle.y < y0);
        assert_eq!(g.state().right_paddle.y, y0);
    }

    #[test]
    fn draw_commands_include_paddles_and_ball() {
        let g = Game::new(1);
        let cmds = g.draw_commands();
        // 30 dashes + 2 paddles + 1 ball
        assert_eq!(cmds.len(), 30 + 2 + 1);
    }
}
