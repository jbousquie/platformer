//! States module
//!
//! The high-level game states and their transitions.

/// Represents the high-level game states.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum GameState {
    /// Title menu: start a run, configure controls, quit.
    Menu,
    /// Active gameplay on the current level.
    Playing,
    /// All lives lost; animated screen, ENTER replays, ESC returns to menu.
    GameOver,
    /// Last level completed; ENTER replays, ESC returns to menu.
    Victory,
}