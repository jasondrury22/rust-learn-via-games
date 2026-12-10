//! Browser front end for Star Barrage (wasm-bindgen).

use std::cell::RefCell;
use std::rc::Rc;

use star_barrage_core::{FIELD_H, FIELD_W, Game, Input, Phase};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent};

struct State {
    game: Game,
    input: Input,
    last_ts: Option<f64>,
}

/// Shared slot so the frame closure can re-register itself.
type FrameCallback = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;

fn err(msg: &str) -> JsValue {
    JsValue::from_str(msg)
}

fn request_frame(f: &Closure<dyn FnMut(f64)>) -> Result<(), JsValue> {
    web_sys::window()
        .ok_or_else(|| err("no window"))?
        .request_animation_frame(f.as_ref().unchecked_ref())?;
    Ok(())
}

/// Entry point: finds the canvas, installs key listeners and starts the frame loop.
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
    let hud = document.get_element_by_id("hud");

    let seed = js_sys::Date::now() as u64;
    let state = Rc::new(RefCell::new(State {
        game: Game::new(seed),
        input: Input::default(),
        last_ts: None,
    }));

    for (name, down) in [("keydown", true), ("keyup", false)] {
        let st = state.clone();
        let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            let mut s = st.borrow_mut();
            let s = &mut *s;
            match map_key(&e.code(), down, &mut s.input) {
                KeyAction::None => {}
                KeyAction::Handled => e.prevent_default(),
                KeyAction::Restart => {
                    e.prevent_default();
                    s.game.restart();
                }
            }
        });
        window.add_event_listener_with_callback(name, cb.as_ref().unchecked_ref())?;
        cb.forget();
    }

    let f: FrameCallback = Rc::new(RefCell::new(None));
    let g = f.clone();
    *g.borrow_mut() = Some(Closure::<dyn FnMut(f64)>::new(move |ts: f64| {
        {
            let mut s = state.borrow_mut();
            let s = &mut *s;
            let dt = match s.last_ts {
                Some(prev) => ((ts - prev) / 1000.0).max(0.0) as f32,
                None => 0.0,
            };
            s.last_ts = Some(ts);
            s.game.tick(dt, s.input);

            let scale = integer_scale(canvas.width(), canvas.height());
            let k = scale as f64;
            ctx.clear_rect(0.0, 0.0, canvas.width() as f64, canvas.height() as f64);
            for c in s.game.draw_commands() {
                ctx.set_fill_style_str(&format!("rgb({},{},{})", c.color.r, c.color.g, c.color.b));
                ctx.fill_rect(
                    (c.x as f64 * k).floor(),
                    (c.y as f64 * k).floor(),
                    (c.w as f64 * k).ceil(),
                    (c.h as f64 * k).ceil(),
                );
            }
            if let Some(h) = &hud {
                h.set_text_content(Some(&hud_text(
                    s.game.score(),
                    s.game.lives(),
                    s.game.phase(),
                )));
            }
        }
        if let Some(cb) = f.borrow().as_ref() {
            let _ = request_frame(cb);
        }
    }));
    match g.borrow().as_ref() {
        Some(cb) => request_frame(cb),
        None => Err(err("frame callback missing")),
    }
}

/// Result of mapping a keyboard event.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyAction {
    /// The key is not used by the game.
    None,
    /// The key updated `Input`; the caller may suppress the browser default.
    Handled,
    /// Enter was pressed; the caller should call `Game::restart`.
    Restart,
}

/// Maps a `KeyboardEvent.code` value to an `Input` change or a restart request.
pub fn map_key(code: &str, down: bool, input: &mut Input) -> KeyAction {
    match code {
        "ArrowLeft" => {
            input.left = down;
            KeyAction::Handled
        }
        "ArrowRight" => {
            input.right = down;
            KeyAction::Handled
        }
        "Space" => {
            input.fire = down;
            KeyAction::Handled
        }
        "Enter" if down => KeyAction::Restart,
        "Enter" => KeyAction::Handled,
        _ => KeyAction::None,
    }
}

/// Largest integer factor by which the playfield fits the canvas; at least 1.
pub fn integer_scale(canvas_w: u32, canvas_h: u32) -> u32 {
    let sx = canvas_w / FIELD_W as u32;
    let sy = canvas_h / FIELD_H as u32;
    sx.min(sy).max(1)
}

/// Text shown in the HUD element.
pub fn hud_text(score: u32, lives: u32, phase: Phase) -> String {
    let status = match phase {
        Phase::Playing => "Playing",
        Phase::GameOver => "Game Over - press Enter to restart",
        Phase::Won => "You Win! - press Enter to restart",
    };
    format!("Score: {score}  Lives: {lives}  {status}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_key_sets_and_clears() {
        let mut i = Input::default();
        assert_eq!(map_key("ArrowLeft", true, &mut i), KeyAction::Handled);
        assert!(i.left);
        map_key("ArrowLeft", false, &mut i);
        assert!(!i.left);
        map_key("ArrowRight", true, &mut i);
        map_key("Space", true, &mut i);
        assert!(i.right && i.fire);
    }

    #[test]
    fn map_key_enter_and_unknown() {
        let mut i = Input::default();
        assert_eq!(map_key("Enter", true, &mut i), KeyAction::Restart);
        assert_eq!(map_key("Enter", false, &mut i), KeyAction::Handled);
        assert_eq!(map_key("KeyA", true, &mut i), KeyAction::None);
        assert_eq!(i, Input::default());
    }

    #[test]
    fn scale_is_at_least_one() {
        assert_eq!(integer_scale(0, 0), 1);
        assert_eq!(integer_scale(100, 100), 1);
        assert_eq!(integer_scale(672, 768), 3);
        assert_eq!(integer_scale(2000, 512), 2);
    }

    #[test]
    fn hud_contains_values() {
        let t = hud_text(120, 2, Phase::Playing);
        assert!(t.contains("120") && t.contains('2') && t.contains("Playing"));
        assert!(hud_text(0, 0, Phase::GameOver).contains("Game Over"));
    }
}
