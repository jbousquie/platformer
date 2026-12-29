//! Systems module
//!
//! Rules applied to the world each frame: collision resolution (physics)
//! and lethality (who dies by touching whom).

pub mod lethality;
pub mod physics;