use macroquad::prelude::*;
use tic_tac_toe_core::layout::{
    self, CELL, Hit, RESET_BUTTON, WINDOW_H, WINDOW_W, cell_rect, hit_test,
};
use tic_tac_toe_core::{Game, Phase, Player};

const BACKGROUND: Color = Color::new(0.11, 0.11, 0.13, 1.0);
const CELL_COLOR: Color = Color::new(0.20, 0.20, 0.23, 1.0);
const CELL_HOVER: Color = Color::new(0.26, 0.26, 0.30, 1.0);
const CELL_WIN: Color = Color::new(0.20, 0.38, 0.24, 1.0);
const BUTTON_COLOR: Color = Color::new(0.30, 0.30, 0.36, 1.0);

fn window_conf() -> Conf {
    Conf {
        window_title: "Tic-Tac-Toe".to_owned(),
        window_width: WINDOW_W as i32,
        window_height: WINDOW_H as i32,
        window_resizable: false,
        ..Default::default()
    }
}

fn player_color(player: Player) -> Color {
    match player {
        Player::X => Color::from_rgba(239, 83, 80, 255),
        Player::O => Color::from_rgba(66, 165, 245, 255),
    }
}

fn draw_centered_text(text: &str, center_x: f32, y: f32, size: u16, color: Color) {
    let dims = measure_text(text, None, size, 1.0);
    draw_text(text, center_x - dims.width / 2.0, y, f32::from(size), color);
}

fn draw_mark(player: Player, row: usize, col: usize) {
    let r = cell_rect(row, col);
    let inset = CELL * 0.24;
    let (left, top) = (r.x + inset, r.y + inset);
    let (right, bottom) = (r.x + r.w - inset, r.y + r.h - inset);
    let color = player_color(player);
    match player {
        Player::X => {
            draw_line(left, top, right, bottom, 6.0, color);
            draw_line(right, top, left, bottom, 6.0, color);
        }
        Player::O => {
            let radius = (right - left) / 2.0;
            draw_circle_lines(r.x + r.w / 2.0, r.y + r.h / 2.0, radius, 6.0, color);
        }
    }
}

fn draw_game(game: &Game) {
    clear_background(BACKGROUND);

    let center = WINDOW_W / 2.0;
    draw_centered_text("Tic-Tac-Toe", center, 50.0, 40, WHITE);

    let status_color = match game.phase() {
        Phase::Playing => player_color(game.current_turn()),
        Phase::Won { winner, .. } => player_color(winner),
        Phase::Draw => LIGHTGRAY,
    };
    draw_centered_text(&game.status_text(), center, 90.0, 28, status_color);

    let (mx, my) = mouse_position();
    let hovered = layout::cell_at(mx, my);
    let winning = match game.phase() {
        Phase::Won { line, .. } => Some(line),
        _ => None,
    };

    for (row, cells) in game.board().iter().enumerate() {
        for (col, mark) in cells.iter().enumerate() {
            let r = cell_rect(row, col);
            let is_winning = winning.is_some_and(|line| line.contains(&(row, col)));
            let fill = if is_winning {
                CELL_WIN
            } else if mark.is_none()
                && game.phase() == Phase::Playing
                && hovered == Some((row, col))
            {
                CELL_HOVER
            } else {
                CELL_COLOR
            };
            draw_rectangle(r.x, r.y, r.w, r.h, fill);
            if let Some(player) = mark {
                draw_mark(*player, row, col);
            }
        }
    }

    let b = RESET_BUTTON;
    draw_rectangle(b.x, b.y, b.w, b.h, BUTTON_COLOR);
    draw_centered_text("Reset Board", center, b.y + 25.0, 24, WHITE);
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new();

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::R) {
            game.reset();
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            match hit_test(mx, my) {
                Hit::Reset => game.reset(),
                // Clicks on taken cells or after the game ends are ignored.
                Hit::Cell { row, col } => {
                    let _ = game.place_mark(row, col);
                }
                Hit::Nothing => {}
            }
        }

        draw_game(&game);
        next_frame().await;
    }
}
