//! States module
//!
//! The high-level game states and their transitions.

/// Represents the high-level game states.
#[derive(Debug, PartialEq, Clone, Copy)]
pub enum GameState {
    /// Title screen; ENTER starts the game.
    Intro,
    /// Active gameplay on the current level.
    Playing,
    /// All lives lost; ENTER restarts the whole game.
    GameOver,
    /// Last level completed; ENTER restarts the whole game.
    Victory,
}