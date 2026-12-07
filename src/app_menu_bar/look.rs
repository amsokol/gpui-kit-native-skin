//! What the application's menu looks like in the window, in each skin that draws it
//! there. The values and where they come from are in `reference/app-menu-bar.md`: change
//! them together.

use gpui::Hsla;
#[cfg(feature = "adwaita")]
use gpui::transparent_black;

use crate::Skin;
#[cfg(feature = "windows")]
use crate::look::argb;
#[cfg(any(feature = "windows", feature = "adwaita"))]
use crate::look::look;
use crate::look::{FocusRing, Look, Palette};

/// A row of the menus' names.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct BarLook {
    pub(super) height: f32,
    /// Around each name's fill.
    pub(super) margin: f32,
    /// Left and right of a name.
    pub(super) padding: f32,
    pub(super) radius: f32,
    pub(super) text_size: f32,
    pub(super) text: Hsla,
    pub(super) disabled: Hsla,
    pub(super) hover: Hsla,
    /// Pressed, or with its menu open.
    pub(super) open: Hsla,
    pub(super) focus: FocusRing,
}

/// What the window shows of the application's menu.
pub(super) enum Drawn {
    /// Nothing: the system shows it at the top of the screen.
    Nothing,
    Bar(BarLook),
    /// A button with all the menus in one.
    Button(Box<ButtonLook>),
}

/// The button, with its menu closed and open.
#[derive(Clone, Copy)]
pub(super) struct ButtonLook {
    pub(super) closed: Look,
    pub(super) open: Look,
}

pub(super) fn drawn(skin: Skin, palette: Palette) -> Drawn {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => Drawn::Nothing,
        #[cfg(feature = "windows")]
        Skin::Windows => Drawn::Bar(windows(skin, palette)),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => Drawn::Button(Box::new(adwaita(skin, palette))),
    }
}

/// `WinUI`'s `MenuBar`.
#[cfg(feature = "windows")]
fn windows(skin: Skin, palette: Palette) -> BarLook {
    let (text, disabled, hover, open) = if palette.dark {
        (0xffff_ffff, 0x5dff_ffff, 0x0fff_ffff, 0x0aff_ffff)
    } else {
        (0xe400_0000, 0x5c00_0000, 0x0900_0000, 0x0600_0000)
    };
    BarLook {
        height: 40.,
        margin: 4.,
        padding: 10.,
        radius: 4.,
        text_size: 14.,
        text: argb(text),
        disabled: argb(disabled),
        hover: argb(hover),
        open: argb(open),
        focus: look(skin, false, palette).focus,
    }
}

/// libadwaita's flat button, as in a header bar; GTK checks it while its menu is open.
#[cfg(feature = "adwaita")]
fn adwaita(skin: Skin, palette: Palette) -> ButtonLook {
    let mut closed = look(skin, false, palette);
    let text = closed.rest.foreground;
    closed.rest.background = transparent_black();
    closed.hover.background = text.opacity(0.07);
    closed.pressed.background = text.opacity(0.16);
    for paint in [&mut closed.rest, &mut closed.hover, &mut closed.pressed] {
        paint.border = transparent_black();
    }
    closed.edge = None;
    let mut open = closed;
    open.rest.background = text.opacity(0.10);
    open.hover.background = text.opacity(0.13);
    open.pressed.background = text.opacity(0.19);
    ButtonLook { closed, open }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::{Drawn, drawn};
    use crate::Skin;
    use crate::look::Palette;

    fn palette(dark: bool) -> Palette {
        Palette {
            dark,
            accent: rgb(0x0035_84e4).into(),
            accent_foreground: gpui::white(),
            background: gpui::white(),
        }
    }

    #[test]
    fn each_system_shows_the_menu_its_way() {
        assert!(matches!(drawn(Skin::Mac, palette(false)), Drawn::Nothing));
        for dark in [false, true] {
            let Drawn::Bar(bar) = drawn(Skin::Windows, palette(dark)) else {
                panic!("Windows has a bar");
            };
            assert!(bar.disabled.a < bar.text.a, "{dark}");
            assert!(bar.open.a < bar.hover.a, "{dark}");
            let Drawn::Button(button) = drawn(Skin::Adwaita, palette(dark)) else {
                panic!("GNOME has a button");
            };
            let (closed, open) = (button.closed, button.open);
            assert_eq!(closed.rest.background.a, 0., "{dark}");
            assert!(closed.hover.background.a < closed.pressed.background.a);
            // Checked is between the pointer's fill and the press's.
            assert!(open.rest.background.a > closed.hover.background.a, "{dark}");
            assert!(
                open.rest.background.a < closed.pressed.background.a,
                "{dark}"
            );
        }
    }
}
