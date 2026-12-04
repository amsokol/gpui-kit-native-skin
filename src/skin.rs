//! Which system's look the controls take.
//!
//! The look is data chosen by a [`Skin`], not `#[cfg]` blocks: every branch compiles
//! and is tested on every system.

use gpui::{App, Global, Pixels};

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

struct AdwaitaTextSize(Option<Pixels>);

impl Global for AdwaitaTextSize {}

/// Sets the size of the text of the controls in the [`Skin::Adwaita`] skin, and redraws
/// the windows. GNOME draws its controls in the size of the user's interface font, which
/// the application reads: the library reads nothing from the system. `None` gives back
/// GNOME's default, 11 pt. The other skins keep the sizes of their systems.
///
/// The font family is not set here: controls draw in the one of the text around them.
pub fn set_adwaita_text_size(cx: &mut App, size: Option<Pixels>) {
    cx.set_global(AdwaitaTextSize(size));
    cx.refresh_windows();
}

/// The text size of a control of `skin` whose own is `own`.
pub(crate) fn text_size(skin: Skin, own: f32, cx: &App) -> f32 {
    cx.try_global::<AdwaitaTextSize>()
        .and_then(|size| size.0)
        .filter(|_| skin == Skin::Adwaita)
        .map_or(own, f32::from)
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, px};

    use super::{Skin, set_adwaita_text_size, set_skin, skin, text_size};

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

    #[gpui::test]
    fn the_applications_text_size_is_for_adwaita_alone(cx: &mut TestAppContext) {
        cx.update(|cx| {
            let sizes = |cx: &gpui::App| {
                [Skin::Mac, Skin::Windows, Skin::Adwaita].map(|skin| text_size(skin, 13., cx))
            };
            assert_eq!(sizes(cx), [13., 13., 13.]);
            set_adwaita_text_size(cx, Some(px(14.)));
            assert_eq!(sizes(cx), [13., 13., 14.]);
            set_adwaita_text_size(cx, None);
            assert_eq!(sizes(cx), [13., 13., 13.]);
        });
    }
}
