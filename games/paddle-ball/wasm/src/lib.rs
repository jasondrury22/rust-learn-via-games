//! Browser front end for Paddle Ball (wasm-bindgen).

use std::cell::RefCell;
use std::rc::Rc;

use paddle_ball_core::{Dir, Game, Input, Phase, Side, WINDOW_HEIGHT, WINDOW_WIDTH};
use wasm_bindgen::JsCast;
use wasm_bindgen::prelude::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, KeyboardEvent};

/// Which movement keys are currently held.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Keys {
    pub left_up: bool,
    pub left_down: bool,
    pub right_up: bool,
    pub right_down: bool,
}

struct State {
    game: Game,
    keys: Keys,
    /// Set by a fresh key press, cleared after every frame.
    any_key: bool,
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

    let seed = js_sys::Date::now() as u64;
    let state = Rc::new(RefCell::new(State {
        game: Game::new(seed),
        keys: Keys::default(),
        any_key: false,
        last_ts: None,
    }));

    for (name, down) in [("keydown", true), ("keyup", false)] {
        let st = state.clone();
        let cb = Closure::<dyn FnMut(KeyboardEvent)>::new(move |e: KeyboardEvent| {
            let mut s = st.borrow_mut();
            let s = &mut *s;
            if map_key(&e.code(), down, &mut s.keys) {
                e.prevent_default();
            }
            if down && !e.repeat() {
                s.any_key = true;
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
            let input = to_input(s.keys, s.any_key);
            s.any_key = false;
            s.game.tick(dt, input);
            draw(&ctx, &canvas, &s.game);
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

fn draw(ctx: &CanvasRenderingContext2d, canvas: &HtmlCanvasElement, game: &Game) {
    let k = canvas.width() as f64 / WINDOW_WIDTH as f64;
    ctx.set_fill_style_str("black");
    ctx.fill_rect(0.0, 0.0, canvas.width() as f64, canvas.height() as f64);
    for c in game.draw_commands() {
        ctx.set_fill_style_str(&format!("rgb({},{},{})", c.color.r, c.color.g, c.color.b));
        ctx.fill_rect(
            c.x as f64 * k,
            c.y as f64 * k,
            c.w as f64 * k,
            c.h as f64 * k,
        );
    }

    let (left, right) = game.scores();
    ctx.set_fill_style_str("white");
    ctx.set_font(&format!("{}px monospace", 64.0 * k));
    ctx.set_text_align("center");
    let _ = ctx.fill_text(&left.to_string(), WINDOW_WIDTH as f64 / 4.0 * k, 70.0 * k);
    let _ = ctx.fill_text(
        &right.to_string(),
        WINDOW_WIDTH as f64 * 3.0 / 4.0 * k,
        70.0 * k,
    );

    if let Phase::WinnerScreen { winner } = game.phase() {
        ctx.set_fill_style_str("rgba(0,0,0,0.6)");
        ctx.fill_rect(0.0, 0.0, canvas.width() as f64, canvas.height() as f64);
        let cx = WINDOW_WIDTH as f64 / 2.0 * k;
        let cy = WINDOW_HEIGHT as f64 / 2.0 * k;
        ctx.set_fill_style_str("yellow");
        ctx.set_font(&format!("{}px monospace", 48.0 * k));
        let _ = ctx.fill_text(winner_text(winner), cx, cy - 20.0 * k);
        ctx.set_fill_style_str("lightgray");
        ctx.set_font(&format!("{}px monospace", 28.0 * k));
        let _ = ctx.fill_text("Press any key to restart", cx, cy + 40.0 * k);
    }
}

/// Updates `keys` for a `KeyboardEvent.code`. Returns true if the key is used by the game.
pub fn map_key(code: &str, down: bool, keys: &mut Keys) -> bool {
    match code {
        "KeyW" => keys.left_up = down,
        "KeyS" => keys.left_down = down,
        "ArrowUp" => keys.right_up = down,
        "ArrowDown" => keys.right_down = down,
        _ => return false,
    }
    true
}

/// Resolves a pair of opposing keys; holding both cancels out.
pub fn dir_from(up: bool, down: bool) -> Dir {
    match (up, down) {
        (true, false) => Dir::Up,
        (false, true) => Dir::Down,
        _ => Dir::None,
    }
}

/// Builds the core `Input` from held keys and the fresh-press flag.
pub fn to_input(keys: Keys, any_key_just_pressed: bool) -> Input {
    Input {
        left_dir: dir_from(keys.left_up, keys.left_down),
        right_dir: dir_from(keys.right_up, keys.right_down),
        any_key_just_pressed,
    }
}

/// Headline shown on the winner screen.
pub fn winner_text(winner: Side) -> &'static str {
    match winner {
        Side::Left => "Player 1 wins!",
        Side::Right => "Player 2 wins!",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_key_sets_and_clears() {
        let mut k = Keys::default();
        assert!(map_key("KeyW", true, &mut k));
        assert!(map_key("ArrowDown", true, &mut k));
        assert!(k.left_up && k.right_down);
        assert!(map_key("KeyW", false, &mut k));
        assert!(!k.left_up);
        assert!(!map_key("KeyZ", true, &mut k));
    }

    #[test]
    fn opposing_keys_cancel() {
        assert_eq!(dir_from(true, true), Dir::None);
        assert_eq!(dir_from(true, false), Dir::Up);
        assert_eq!(dir_from(false, true), Dir::Down);
    }

    #[test]
    fn input_combines_keys_and_press_flag() {
        let keys = Keys {
            left_down: true,
            right_up: true,
            ..Keys::default()
        };
        let i = to_input(keys, true);
        assert_eq!(i.left_dir, Dir::Down);
        assert_eq!(i.right_dir, Dir::Up);
        assert!(i.any_key_just_pressed);
    }

    #[test]
    fn winner_text_names_player() {
        assert!(winner_text(Side::Left).contains('1'));
        assert!(winner_text(Side::Right).contains('2'));
    }
}
