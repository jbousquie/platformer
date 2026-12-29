//! Gamepad module
//!
//! Minimal gamepad support (gilrs): the "back" buttons (Xbox `B` /
//! PlayStation circle / Switch `B`, or `Select`/`Back`) are the gamepad
//! equivalents of ESC. The main loop polls gilrs exactly once per frame via
//! [`poll`], so presses are never stale when switching game states.

use std::sync::{Mutex, OnceLock};

use gilrs::{Button, EventType, Gilrs};

/// Process-wide gamepad poller, created on first use; `None` when the
/// gamepad backend could not be initialised (gamepad input then ignored).
static GILRS: OnceLock<Mutex<Option<Gilrs>>> = OnceLock::new();

/// Drains the gamepad event queue once; returns `true` if a back button
/// (`East` or `Select`) was pressed since the previous call.
///
/// Call exactly once per frame from the main loop, whatever the game state,
/// so the queue never accumulates stale presses.
pub fn poll() -> bool {
    let mut guard = GILRS
        .get_or_init(|| Mutex::new(Gilrs::new().ok()))
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let Some(gilrs) = guard.as_mut() else {
        return false;
    };
    let mut pressed = false;
    while let Some(event) = gilrs.next_event() {
        if let EventType::ButtonPressed(button, _) = event.event {
            if button == Button::East || button == Button::Select {
                pressed = true;
            }
        }
    }
    pressed
}