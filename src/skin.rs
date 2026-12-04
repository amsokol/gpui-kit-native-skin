//! Which system's look the controls take.
//!
//! The look is data chosen by a [`Skin`], not `#[cfg]` blocks: every branch compiles
//! and is tested on every system.

use gpui::{App, Global};

/// The system whose controls are imitated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skin {
    /// macOS.
    Mac,
    /// Windows 11.
    Windows,
    /// GNOME's libadwaita, for Linux and the other desktops.
    Adwaita,
}

impl Skin {
    /// The skin of the system this build runs on.
    #[must_use]
    pub fn current() -> Self {
        if cfg!(target_os = "macos") {
            Self::Mac
        } else if cfg!(target_os = "windows") {
            Self::Windows
        } else {
            Self::Adwaita
        }
    }
}

struct Chosen(Skin);

impl Global for Chosen {}

/// Gives every control this skin from now on, in place of the system's own, and redraws
/// the windows. A control's own `skin` still wins.
pub fn set_skin(cx: &mut App, skin: Skin) {
    cx.set_global(Chosen(skin));
    cx.refresh_windows();
}

/// The skin controls take: the one of [`set_skin`], or else the system's.
#[must_use]
pub fn skin(cx: &App) -> Skin {
    cx.try_global::<Chosen>()
        .map_or_else(Skin::current, |chosen| chosen.0)
}

#[cfg(test)]
mod tests {
    use gpui::TestAppContext;

    use super::{Skin, set_skin, skin};

    #[gpui::test]
    fn the_systems_skin_until_one_is_set(cx: &mut TestAppContext) {
        cx.update(|cx| {
            assert_eq!(skin(cx), Skin::current());
            for chosen in [Skin::Mac, Skin::Windows, Skin::Adwaita] {
                set_skin(cx, chosen);
                assert_eq!(skin(cx), chosen);
            }
        });
    }
}
