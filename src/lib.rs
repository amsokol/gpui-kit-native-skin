//! Controls for [GPUI Kit](https://gpui-kit.com) that look like those of the system:
//! macOS, Windows 11 and GNOME (Adwaita).
//!
//! The behavior (clicks, focus, keyboard, accessibility) is that of the unstyled
//! controls of `gpui::base`; this crate draws them. Call `gpui::init` first: the colors
//! follow the light or dark mode of GPUI Kit's theme, and its `primary` color is the
//! accent.
//!
//! The controls are drawn, not the system's own widgets: [`Button`] and [`Select`].

// Tests may panic. clippy.toml covers `unwrap`, `expect`, `panic!` and indexing;
// the rest of the no-panic lints (Cargo.toml) are allowed here, in test builds only.
#![cfg_attr(
    test,
    allow(
        clippy::disallowed_macros,
        clippy::string_slice,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        reason = "tests may panic"
    )
)]

mod button;
mod draw;
mod look;
mod select;
mod skin;

pub use button::Button;
pub use select::Select;
pub use skin::{Skin, set_skin, skin};
