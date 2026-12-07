//! What a button with a menu looks like in each skin: a push button with an arrow after
//! its label. The values and where they come from are in `reference/menu-button.md`:
//! change them together.

use crate::Skin;
use crate::look::{Look, Palette, argb, look};

/// A push button's look, and its arrow.
pub(super) struct MenuButtonLook {
    pub(super) face: Look,
    pub(super) arrow_size: f32,
    /// Between the label and the arrow.
    pub(super) arrow_gap: f32,
    /// The arrow's color, when it is not the label's.
    pub(super) arrow_color: Option<gpui::Hsla>,
    /// Whether a button with an icon alone has the arrow too.
    pub(super) arrow_by_an_icon: bool,
}

pub(super) fn menu_button_look(skin: Skin, palette: Palette) -> MenuButtonLook {
    let face = look(skin, false, palette);
    match skin {
        // The "Pulldown Buttons" of Apple's UI kit.
        #[cfg(feature = "macos")]
        Skin::Mac => {
            let mut face = face;
            face.metrics.padding = 12.;
            face.metrics.padding_with_icon = 12.;
            MenuButtonLook {
                face,
                arrow_size: 12.,
                arrow_gap: 6.,
                arrow_color: None,
                arrow_by_an_icon: true,
            }
        }
        // WinUI's `DropDownButton`.
        #[cfg(feature = "windows")]
        Skin::Windows => MenuButtonLook {
            face,
            arrow_size: 12.,
            arrow_gap: 8.,
            arrow_color: Some(if palette.dark {
                argb(0xc5ff_ffff)
            } else {
                argb(0x9e00_0000)
            }),
            arrow_by_an_icon: true,
        },
        // libadwaita's `menubutton`, which has no arrow beside an icon alone.
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => {
            let mut face = face;
            face.metrics.padding = 9.;
            MenuButtonLook {
                face,
                arrow_size: 16.,
                arrow_gap: 4.,
                arrow_color: None,
                arrow_by_an_icon: false,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::menu_button_look;
    use crate::Skin;
    use crate::look::{Palette, look};

    fn palette() -> Palette {
        Palette {
            dark: false,
            accent: rgb(0x0035_84e4).into(),
            accent_foreground: gpui::white(),
            background: gpui::white(),
        }
    }

    #[test]
    fn it_is_a_button_with_an_arrow() {
        for skin in [Skin::Mac, Skin::Windows, Skin::Adwaita] {
            let menu = menu_button_look(skin, palette());
            let button = look(skin, false, palette());
            assert_eq!(menu.face.rest, button.rest, "{skin:?}");
            assert_eq!(menu.face.metrics.height, button.metrics.height, "{skin:?}");
        }
    }

    #[test]
    fn only_gnome_leaves_the_arrow_off_an_icon() {
        let by_icon = [Skin::Mac, Skin::Windows, Skin::Adwaita]
            .map(|skin| menu_button_look(skin, palette()).arrow_by_an_icon);
        assert_eq!(by_icon, [true, true, false]);
    }
}
