//! Which system's look the controls take.
//!
//! The look is data chosen by a [`Skin`], not `#[cfg]` blocks by system: every skin that
//! is built compiles and is tested on every system. Only the crate's features, one for
//! each skin, leave a skin out.

use gpui::{App, Global, Pixels};

/// The system whose controls are imitated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skin {
    /// macOS. With the feature `macos`.
    #[cfg(feature = "macos")]
    Mac,
    /// Windows 11. With the feature `windows`.
    #[cfg(feature = "windows")]
    Windows,
    /// GNOME's libadwaita, for Linux and the other desktops. With the feature `adwaita`.
    #[cfg(feature = "adwaita")]
    Adwaita,
}

impl Skin {
    /// The first skin that is built of GNOME's, Windows' and the Mac's.
    #[cfg(feature = "adwaita")]
    const FIRST: Self = Self::Adwaita;
    #[cfg(all(not(feature = "adwaita"), feature = "windows"))]
    const FIRST: Self = Self::Windows;
    #[cfg(all(not(feature = "adwaita"), not(feature = "windows")))]
    const FIRST: Self = Self::Mac;

    /// The skin of the system this build runs on. If that skin is not built, or the system
    /// has none, the first that is built of GNOME's, Windows' and the Mac's.
    #[must_use]
    pub fn current() -> Self {
        Self::of(std::env::consts::OS)
    }

    /// The skin for the system of this name, as [`std::env::consts::OS`] gives it.
    fn of(system: &str) -> Self {
        match system {
            #[cfg(feature = "macos")]
            "macos" => Self::Mac,
            #[cfg(feature = "windows")]
            "windows" => Self::Windows,
            // GNOME's is for Linux and the other desktops.
            _ => Self::FIRST,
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

/// Sets the size of the text of the controls in the GNOME skin, and redraws the windows.
/// Without the feature `adwaita` it changes nothing. GNOME draws its controls in the size of the user's interface font, which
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
        .filter(|_| is_adwaita(skin))
        .map_or(own, f32::from)
}

#[cfg(feature = "adwaita")]
fn is_adwaita(skin: Skin) -> bool {
    skin == Skin::Adwaita
}

#[cfg(not(feature = "adwaita"))]
fn is_adwaita(_: Skin) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use gpui::{TestAppContext, px};

    use super::{Skin, set_adwaita_text_size, set_skin, skin, text_size};

    #[test]
    fn each_system_has_its_skin() {
        let systems = ["macos", "windows", "linux", "freebsd"];
        assert_eq!(
            systems.map(Skin::of),
            [Skin::Mac, Skin::Windows, Skin::Adwaita, Skin::Adwaita]
        );
    }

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
