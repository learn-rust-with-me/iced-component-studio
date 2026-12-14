//! Reusable, message-driven Iced components. The caller owns all application state.
#![forbid(unsafe_code)]

pub mod components;
pub mod theme;
pub mod tokens {
    //! Compile-time constants generated from the canonical JSON token file.
    include!(concat!(env!("OUT_DIR"), "/tokens.rs"));
}

pub use components::*;
pub use theme::{Mode, studio_theme};
