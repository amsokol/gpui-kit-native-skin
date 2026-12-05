//! What a sidebar looks like in each skin. The values and where they come from are in
//! `reference/sidebar.md`: change them together.

use gpui::{Hsla, transparent_black};

use crate::Skin;
use crate::look::{FocusRing, Palette, argb, black, look, solid, white};

/// The colors of an item's row in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ItemPaint {
    pub(crate) background: Hsla,
    pub(crate) foreground: Hsla,
}

/// The colors of an item that is chosen or not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ItemStates {
    pub(crate) rest: ItemPaint,
    pub(crate) hover: ItemPaint,
    pub(crate) pressed: ItemPaint,
}

/// Everything needed to draw a sidebar, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SidebarLook {
    /// Clear where the system lets the window's background through.
    pub(crate) background: Hsla,
    /// A line of 1 px between the sidebar and the content.
    pub(crate) separator: Option<Hsla>,
    /// Above the first item and below the last, past the items' own spacing.
    pub(crate) padding_y: f32,
    pub(crate) row_height: f32,
    /// Between two rows.
    pub(crate) row_spacing: f32,
    /// From the sidebar's edges to a row.
    pub(crate) row_margin: f32,
    pub(crate) row_radius: f32,
    /// From a row's edge to its label.
    pub(crate) row_padding: f32,
    pub(crate) text_size: f32,
    pub(crate) item: ItemStates,
    /// The chosen item while the sidebar has the focus.
    pub(crate) chosen: ItemStates,
    /// The chosen item while it has not.
    pub(crate) chosen_unfocused: ItemStates,
    /// A short bar of this color at the start of the chosen row, as Windows draws it.
    pub(crate) pill: Option<Hsla>,
    /// Around the chosen row, when the keyboard moved the focus there.
    pub(crate) focus: Option<FocusRing>,
}

pub(crate) fn sidebar_look(skin: Skin, palette: Palette) -> SidebarLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

fn paint(background: Hsla, foreground: Hsla) -> ItemPaint {
    ItemPaint {
        background,
        foreground,
    }
}

/// An item that neither the pointer nor a press changes.
fn still(paint: ItemPaint) -> ItemStates {
    ItemStates {
        rest: paint,
        hover: paint,
        pressed: paint,
    }
}

/// Estimates: Apple publishes no values for these (`reference/sidebar.md`).
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> SidebarLook {
    // The sidebar is translucent in macOS; these are solid colors in its place.
    let (background, separator, text, gray) = if palette.dark {
        (solid(0x002a_2a2c), black(0.5), white(0.85), white(0.12))
    } else {
        (solid(0x00ec_ecec), black(0.1), black(0.85), black(0.1))
    };
    SidebarLook {
        background,
        separator: Some(separator),
        padding_y: 10.,
        row_height: 28.,
        row_spacing: 0.,
        row_margin: 10.,
        row_radius: 6.,
        row_padding: 8.,
        text_size: 13.,
        item: still(paint(transparent_black(), text)),
        chosen: still(paint(palette.accent, palette.accent_foreground)),
        chosen_unfocused: still(paint(gray, text)),
        pill: None,
        focus: None,
    }
}

#[cfg(feature = "windows")]
fn windows(palette: Palette) -> SidebarLook {
    let (text, pressed_text, secondary, tertiary) = if palette.dark {
        (
            argb(0xffff_ffff),
            argb(0xc5ff_ffff),
            argb(0x0fff_ffff),
            argb(0x0aff_ffff),
        )
    } else {
        (
            argb(0xe400_0000),
            argb(0x9e00_0000),
            argb(0x0900_0000),
            argb(0x0600_0000),
        )
    };
    let chosen = ItemStates {
        rest: paint(secondary, text),
        hover: paint(tertiary, text),
        pressed: paint(secondary, pressed_text),
    };
    let button = look(Skin::Windows, false, palette);
    SidebarLook {
        background: transparent_black(),
        separator: None,
        // An estimate, over the items' own margin of 2.
        padding_y: 2.,
        row_height: 36.,
        row_spacing: 4.,
        row_margin: 4.,
        row_radius: 4.,
        // The empty icon column of 8 and the label's margin of 4.
        row_padding: 12.,
        text_size: 14.,
        item: ItemStates {
            rest: paint(transparent_black(), text),
            hover: paint(secondary, text),
            pressed: paint(tertiary, pressed_text),
        },
        chosen,
        chosen_unfocused: chosen,
        // The pill takes the accent shade of an accent button.
        pill: Some(look(Skin::Windows, true, palette).rest.background),
        focus: Some(button.focus),
    }
}

#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> SidebarLook {
    let (background, separator, text) = if palette.dark {
        (solid(0x002e_2e32), argb(0x5c00_0006), white(1.))
    } else {
        (solid(0x00eb_ebed), argb(0x1200_0006), argb(0xcc00_0006))
    };
    // The fills are shares of the text color.
    let fill = |share| paint(text.opacity(share), text);
    let chosen = ItemStates {
        rest: fill(0.1),
        hover: fill(0.13),
        pressed: fill(0.19),
    };
    SidebarLook {
        background,
        separator: Some(separator),
        // 6 px with half of the spacing between two rows.
        padding_y: 5.,
        row_height: 36.,
        row_spacing: 2.,
        row_margin: 6.,
        row_radius: 9.,
        row_padding: 14.,
        // 11 pt, GNOME's default.
        text_size: 14.67,
        item: ItemStates {
            rest: paint(transparent_black(), text),
            hover: fill(0.07),
            pressed: fill(0.16),
        },
        chosen,
        chosen_unfocused: chosen,
        pill: None,
        focus: Some(FocusRing {
            color: palette.accent.opacity(0.5),
            width: 2.,
            offset: -2.,
            inner: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::sidebar_look;
    use crate::Skin;
    use crate::look::Palette;

    const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

    fn palette(dark: bool) -> Palette {
        Palette {
            dark,
            accent: rgb(0x0035_84e4).into(),
            accent_foreground: gpui::white(),
            background: if dark { gpui::black() } else { gpui::white() },
        }
    }

    #[test]
    fn each_skin_has_its_own_rows() {
        let rows = SKINS.map(|skin| {
            let look = sidebar_look(skin, palette(false));
            (look.row_height, look.row_spacing, look.row_radius)
        });
        assert_eq!(rows, [(28., 0., 6.), (36., 4., 4.), (36., 2., 9.)]);
    }

    #[test]
    fn the_chosen_item_stands_out() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = sidebar_look(skin, palette(dark));
                assert_ne!(look.chosen.rest, look.item.rest, "{skin:?} {dark}");
                assert_ne!(
                    look.chosen_unfocused.rest, look.item.rest,
                    "{skin:?} {dark}"
                );
            }
        }
    }

    #[test]
    fn only_macos_paints_the_focused_choice_with_the_accent() {
        let mac = sidebar_look(Skin::Mac, palette(false));
        assert_eq!(mac.chosen.rest.background, palette(false).accent);
        assert_ne!(mac.chosen_unfocused.rest.background, palette(false).accent);
        for skin in [Skin::Windows, Skin::Adwaita] {
            let look = sidebar_look(skin, palette(false));
            assert_eq!(look.chosen, look.chosen_unfocused, "{skin:?}");
        }
    }

    #[test]
    fn only_windows_has_a_pill() {
        let pills = SKINS.map(|skin| sidebar_look(skin, palette(false)).pill.is_some());
        assert_eq!(pills, [false, true, false]);
    }
}
