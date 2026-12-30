//! # Web
//!
//! Everything the game needs to run in a browser. The page around it draws
//! the buttons for touch screens and sends them as key presses.

pub mod environment;

#[cfg(target_arch = "wasm32")]
mod page;

#[cfg(target_arch = "wasm32")]
pub use page::{WebPlugin, window};
