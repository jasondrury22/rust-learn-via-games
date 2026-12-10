//! Browser front end for Tic-Tac-Toe (wasm-bindgen).

use std::cell::RefCell;
use std::f64::consts::TAU;
use std::rc::Rc;

use tic_tac_toe_core::layout::{
    self, CELL, Hit, RESET_BUTTON, WINDOW_H, WINDOW_W, cell_rect, hit_test,
};
use tic_tac_toe_core::{Game, Phase, Player};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent, MouseEvent};

fn err(msg: &str) -> JsValue {
    JsValue::from_str(msg)
}

/// Entry point: finds the canvas, installs input listeners and draws the first frame.
#[wasm_bindgen]
pub fn start() -> Result<(), JsValue> {
    console_error_panic_hook::set_once();

    let window = web_sys::window().ok_or_else(|| err("no window"))?;
    let document = window.document().ok_or_else(|| err("no document"))?;
    let canvas: HtmlCanvasElement = document
        .get_element_by_id("game")
        .ok_or_else(|| err("canvas #game not found"))?
        .dyn_into()?;
    let ctx: CanvasRenderingContext2d = canvas
        .get_context("2d")?
        .ok_or_else(|| err("2d context unavailable"))?
        .dyn_into()?;

    let game = Rc::new(RefCell::new(Game::new()));
    draw(&ctx, &game.borrow(), None);

    {
        let (game, ctx) = (game.clone(), ctx.clone());
        let cb = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
            let (x, y) = (e.offset_x() as f32, e.offset_y() as f32);
            let mut g = game.borrow_mut();
            match hit_test(x, y) {
                Hit::Reset => g.reset(),
                // Clicks on taken cells or after the game ends are ignored.
                Hit::Cell { row, col } => {
                    let _ = g.place_mark(row, col);
                }
                Hit::Nothing => {}
            }
            draw(&ctx, &g, layout::cell_at(x, y));
        });
        canvas.add_event_listener_with_callback("mousedown", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    {
        let (game, ctx) = (game.clone(), ctx.clone());
        let cb = Closure::<dyn FnMut(MouseEvent)>::new(move |e: MouseEvent| {
            let hovered = layout::cell_at(e.offset_x() as f32, e.offset_y() as f32);
            draw(&ctx, &game.borrow(), hovered);
        });
        canvas.add_event_listener_with_callback("mousemove", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    {
        let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            if e.code() == "KeyR" {
                let mut g = game.borrow_mut();
                g.reset();
                draw(&ctx, &g, None);
            }
        });
        window.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    Ok(())
}

/// CSS color for a player's mark.
pub fn player_css(player: Player) -> &'static str {
    match player {
        Player::X => "rgb(239,83,80)",
        Player::O => "rgb(66,165,245)",
    }
}

fn draw(ctx: &CanvasRenderingContext2d, game: &Game, hovered: Option<(usize, usize)>) {
    ctx.set_fill_style_str("rgb(28,28,33)");
    ctx.fill_rect(0.0, 0.0, f64::from(WINDOW_W), f64::from(WINDOW_H));

    ctx.set_text_align("center");
    let center = f64::from(WINDOW_W) / 2.0;
    ctx.set_fill_style_str("white");
    ctx.set_font("bold 36px sans-serif");
    let _ = ctx.fill_text("Tic-Tac-Toe", center, 50.0);

    let status_color = match game.phase() {
        Phase::Playing => player_css(game.current_turn()),
        Phase::Won { winner, .. } => player_css(winner),
        Phase::Draw => "lightgray",
    };
    ctx.set_fill_style_str(status_color);
    ctx.set_font("bold 24px sans-serif");
    let _ = ctx.fill_text(&game.status_text(), center, 90.0);

    let winning = match game.phase() {
        Phase::Won { line, .. } => Some(line),
        _ => None,
    };
    for (row, cells) in game.board().iter().enumerate() {
        for (col, mark) in cells.iter().enumerate() {
            let r = cell_rect(row, col);
            let is_winning = winning.is_some_and(|line| line.contains(&(row, col)));
            let fill = if is_winning {
                "rgb(51,97,61)"
            } else if mark.is_none()
                && game.phase() == Phase::Playing
                && hovered == Some((row, col))
            {
                "rgb(66,66,77)"
            } else {
                "rgb(51,51,59)"
            };
            ctx.set_fill_style_str(fill);
            ctx.fill_rect(
                f64::from(r.x),
                f64::from(r.y),
                f64::from(r.w),
                f64::from(r.h),
            );
            if let Some(player) = mark {
                draw_mark(ctx, *player, row, col);
            }
        }
    }

    let b = RESET_BUTTON;
    ctx.set_fill_style_str("rgb(77,77,92)");
    ctx.fill_rect(
        f64::from(b.x),
        f64::from(b.y),
        f64::from(b.w),
        f64::from(b.h),
    );
    ctx.set_fill_style_str("white");
    ctx.set_font("20px sans-serif");
    let _ = ctx.fill_text("Reset Board", center, f64::from(b.y) + 25.0);
}

fn draw_mark(ctx: &CanvasRenderingContext2d, player: Player, row: usize, col: usize) {
    let r = cell_rect(row, col);
    let inset = f64::from(CELL) * 0.24;
    let (left, top) = (f64::from(r.x) + inset, f64::from(r.y) + inset);
    let (right, bottom) = (
        f64::from(r.x) + f64::from(r.w) - inset,
        f64::from(r.y) + f64::from(r.h) - inset,
    );
    ctx.set_stroke_style_str(player_css(player));
    ctx.set_line_width(6.0);
    ctx.begin_path();
    match player {
        Player::X => {
            ctx.move_to(left, top);
            ctx.line_to(right, bottom);
            ctx.move_to(right, top);
            ctx.line_to(left, bottom);
        }
        Player::O => {
            let cx = f64::from(r.x) + f64::from(r.w) / 2.0;
            let cy = f64::from(r.y) + f64::from(r.h) / 2.0;
            let _ = ctx.arc(cx, cy, (right - left) / 2.0, 0.0, TAU);
        }
    }
    ctx.stroke();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn players_have_distinct_colors() {
        assert_ne!(player_css(Player::X), player_css(Player::O));
    }
}
