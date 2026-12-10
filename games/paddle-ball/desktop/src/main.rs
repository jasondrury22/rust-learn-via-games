use std::collections::HashSet;

use macroquad::prelude::*;
use paddle_ball_core::{
    Dir, Game, GameState, Input, Phase, Side, WINDOW_HEIGHT, WINDOW_WIDTH, is_suppressed,
};

fn window_conf() -> Conf {
    Conf {
        window_title: "Paddle Ball".to_owned(),
        window_width: WINDOW_WIDTH as i32,
        window_height: WINDOW_HEIGHT as i32,
        window_resizable: false,
        ..Default::default()
    }
}

/// Seed from the wall clock. Lives here, not in core, so core stays deterministic.
fn clock_seed() -> u64 {
    (miniquad::date::now() * 1000.0) as u64
}

fn dir_from_keys(up: KeyCode, down: KeyCode) -> Dir {
    match (is_key_down(up), is_key_down(down)) {
        (true, false) => Dir::Up,
        (false, true) => Dir::Down,
        _ => Dir::None,
    }
}

fn draw_centered_text(text: &str, y: f32, size: u16, color: Color) {
    let dims = measure_text(text, None, size, 1.0);
    draw_text(
        text,
        (WINDOW_WIDTH - dims.width) / 2.0,
        y,
        size as f32,
        color,
    );
}

fn draw_score(score: u32, center_x: f32) {
    let size = 64;
    let text = score.to_string();
    let dims = measure_text(&text, None, size, 1.0);
    draw_text(&text, center_x - dims.width / 2.0, 70.0, size as f32, WHITE);
}

fn draw_game(game: &Game) {
    clear_background(BLACK);

    for c in game.draw_commands() {
        draw_rectangle(
            c.x,
            c.y,
            c.w,
            c.h,
            Color::from_rgba(c.color.r, c.color.g, c.color.b, 255),
        );
    }

    let state: &GameState = game.state();
    draw_score(state.left_score, WINDOW_WIDTH / 4.0);
    draw_score(state.right_score, WINDOW_WIDTH * 3.0 / 4.0);

    if let Phase::WinnerScreen { winner } = state.phase {
        draw_rectangle(
            0.0,
            0.0,
            WINDOW_WIDTH,
            WINDOW_HEIGHT,
            Color::new(0.0, 0.0, 0.0, 0.6),
        );
        let title = match winner {
            Side::Left => "Player 1 wins!",
            Side::Right => "Player 2 wins!",
        };
        draw_centered_text(title, WINDOW_HEIGHT / 2.0 - 40.0, 60, YELLOW);
        draw_centered_text(
            &format!("{} - {}", state.left_score, state.right_score),
            WINDOW_HEIGHT / 2.0 + 20.0,
            48,
            WHITE,
        );
        draw_centered_text(
            "Press any key to restart",
            WINDOW_HEIGHT / 2.0 + 80.0,
            32,
            LIGHTGRAY,
        );
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new(clock_seed());

    // Keys that were held when the winner screen appeared. Each one is
    // ignored for restart until it has been released.
    let mut suppressed: HashSet<KeyCode> = HashSet::new();

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }

        let on_winner_screen = matches!(game.phase(), Phase::WinnerScreen { .. });
        let any_key_just_pressed = if on_winner_screen {
            suppressed.retain(|key| is_key_down(*key));
            get_keys_pressed().iter().any(|key| {
                *key != KeyCode::Escape
                    && !is_suppressed(suppressed.contains(key), is_key_down(*key))
            })
        } else {
            false
        };

        let input = Input {
            left_dir: dir_from_keys(KeyCode::W, KeyCode::S),
            right_dir: dir_from_keys(KeyCode::Up, KeyCode::Down),
            any_key_just_pressed,
        };

        game.tick(get_frame_time(), input);
        if !on_winner_screen && matches!(game.phase(), Phase::WinnerScreen { .. }) {
            suppressed = get_keys_down();
        }

        draw_game(&game);
        next_frame().await;
    }
}
