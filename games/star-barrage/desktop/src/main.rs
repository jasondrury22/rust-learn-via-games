use macroquad::prelude::*;
use star_barrage_core::{FIELD_H, FIELD_W, Game, Input, Phase};

/// Solid color for the window border area.
const BORDER_COLOR: Color = Color::new(0.05, 0.05, 0.08, 1.0);
const FIELD_COLOR: Color = BLACK;

fn window_conf() -> Conf {
    Conf {
        window_title: "Star Barrage".to_owned(),
        window_width: (FIELD_W as i32) * 3,
        window_height: (FIELD_H as i32) * 3,
        ..Default::default()
    }
}

/// Largest integer factor (at least 1) such that the playfield fits in the window.
fn integer_scale(screen_w: f32, screen_h: f32) -> f32 {
    let s = (screen_w / FIELD_W).min(screen_h / FIELD_H).floor();
    if s.is_finite() && s >= 1.0 { s } else { 1.0 }
}

fn phase_label(phase: Phase) -> &'static str {
    match phase {
        Phase::Playing => "Playing",
        Phase::GameOver => "Game Over - press Enter to restart",
        Phase::Won => "You Win! - press Enter to restart",
    }
}

/// Text shown in the HUD for the given score, lives, and phase.
fn hud_text(score: u32, lives: u32, phase: Phase) -> String {
    format!("Score: {score}  Lives: {lives}  {}", phase_label(phase))
}

/// Seed from the wall clock. Lives here, not in core, so core stays deterministic.
fn clock_seed() -> u64 {
    (miniquad::date::now() * 1000.0) as u64
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut game = Game::new(clock_seed());

    loop {
        if is_key_pressed(KeyCode::Escape) {
            break;
        }
        if is_key_pressed(KeyCode::Enter) {
            game.restart();
        }

        let input = Input {
            left: is_key_down(KeyCode::Left),
            right: is_key_down(KeyCode::Right),
            fire: is_key_down(KeyCode::Space),
        };
        game.tick(get_frame_time(), input);

        clear_background(BORDER_COLOR);
        let sw = screen_width();
        let sh = screen_height();
        let scale = integer_scale(sw, sh);
        let ox = ((sw - FIELD_W * scale) / 2.0).floor();
        let oy = ((sh - FIELD_H * scale) / 2.0).floor();
        draw_rectangle(ox, oy, FIELD_W * scale, FIELD_H * scale, FIELD_COLOR);

        for c in game.draw_commands() {
            draw_rectangle(
                ox + c.x * scale,
                oy + c.y * scale,
                c.w * scale,
                c.h * scale,
                Color::from_rgba(c.color.r, c.color.g, c.color.b, 255),
            );
        }

        draw_text(
            hud_text(game.score(), game.lives(), game.phase()),
            ox + 4.0 * scale,
            oy + 12.0 * scale,
            (8.0 * scale).max(16.0),
            WHITE,
        );

        next_frame().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_default_window_is_three() {
        assert_eq!(integer_scale(672.0, 768.0), 3.0);
    }

    #[test]
    fn scale_limited_by_smaller_axis_and_min_one() {
        assert_eq!(integer_scale(2000.0, 520.0), 2.0);
        assert_eq!(integer_scale(100.0, 100.0), 1.0);
    }

    #[test]
    fn hud_formats_fields() {
        assert_eq!(
            hud_text(120, 2, Phase::Playing),
            "Score: 120  Lives: 2  Playing"
        );
    }
}
