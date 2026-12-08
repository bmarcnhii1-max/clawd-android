uniffi::setup_scaffolding!();

pub mod anim;
pub mod ffi;
mod rng;
pub mod games_jump;
pub mod games_pairs;
pub mod reactions;
pub mod sprite_data;
pub mod tg;
pub use anim::*;
pub use games_jump::*;
pub use games_pairs::*;
pub use reactions::*;
pub use sprite_data::*;
pub use tg::*;
