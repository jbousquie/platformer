//! Controls module
//!
//! The player's control scheme: four actions (move left, move right, jump,
//! interact) bound to keyboard keys. The scheme is user-configurable from the
//! menu's options screen and is passed to the player each frame.

use macroquad::prelude::KeyCode;

/// The four player actions and their key bindings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ControlScheme {
    /// Move left.
    pub left: KeyCode,
    /// Move right.
    pub right: KeyCode,
    /// Jump.
    pub jump: KeyCode,
    /// Grab / drop / throw.
    pub interact: KeyCode,
}

impl Default for ControlScheme {
    fn default() -> Self {
        Self {
            left: KeyCode::Left,
            right: KeyCode::Right,
            jump: KeyCode::Up,
            interact: KeyCode::Space,
        }
    }
}

/// The four rebindable actions, in menu display order.
pub const ACTION_NAMES: [(&str, fn(&ControlScheme) -> KeyCode, fn(&mut ControlScheme, KeyCode)); 4] = [
    (
        "Move left",
        |c| c.left,
        |c, k| c.left = k,
    ),
    (
        "Move right",
        |c| c.right,
        |c, k| c.right = k,
    ),
    (
        "Jump",
        |c| c.jump,
        |c, k| c.jump = k,
    ),
    (
        "Interact",
        |c| c.interact,
        |c, k| c.interact = k,
    ),
];

/// Human-readable name of a key, for the options screen.
pub fn key_name(key: KeyCode) -> String {
    use KeyCode::*;
    match key {
        Left => "Left".to_string(),
        Right => "Right".to_string(),
        Up => "Up".to_string(),
        Down => "Down".to_string(),
        Space => "Space".to_string(),
        Enter => "Enter".to_string(),
        Escape => "Escape".to_string(),
        Tab => "Tab".to_string(),
        Backspace => "Backspace".to_string(),
        LeftShift => "L-Shift".to_string(),
        LeftControl => "L-Ctrl".to_string(),
        LeftAlt => "L-Alt".to_string(),
        RightShift => "R-Shift".to_string(),
        RightControl => "R-Ctrl".to_string(),
        RightAlt => "R-Alt".to_string(),
        A => "A".to_string(),
        B => "B".to_string(),
        C => "C".to_string(),
        D => "D".to_string(),
        E => "E".to_string(),
        F => "F".to_string(),
        G => "G".to_string(),
        H => "H".to_string(),
        I => "I".to_string(),
        J => "J".to_string(),
        K => "K".to_string(),
        L => "L".to_string(),
        M => "M".to_string(),
        N => "N".to_string(),
        O => "O".to_string(),
        P => "P".to_string(),
        Q => "Q".to_string(),
        R => "R".to_string(),
        S => "S".to_string(),
        T => "T".to_string(),
        U => "U".to_string(),
        V => "V".to_string(),
        W => "W".to_string(),
        X => "X".to_string(),
        Y => "Y".to_string(),
        Z => "Z".to_string(),
        _ => format!("{key:?}"),
    }
}