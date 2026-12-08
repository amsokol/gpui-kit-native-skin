//! What a list box and its rows look like in each skin. The values and where they come
//! from are in `reference/list-box.md`: change them together.

use gpui::{Hsla, transparent_black};

use crate::Skin;
#[cfg(feature = "windows")]
use crate::look::argb;
#[cfg(feature = "windows")]
use crate::look::look;
#[cfg(any(feature = "macos", feature = "adwaita"))]
use crate::look::solid;
use crate::look::{FocusRing, Palette};
#[cfg(feature = "macos")]
use crate::look::{black, white};

/// One line of text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct TextLook {
    pub(super) size: f32,
    pub(super) line: f32,
}

/// The colors of a row that is chosen or not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Face {
    pub(super) background: Hsla,
    /// With the pointer on the row.
    pub(super) hover: Hsla,
    pub(super) pressed: Hsla,
    pub(super) title: Hsla,
    pub(super) description: Hsla,
    pub(super) icon: Hsla,
}

/// Everything needed to draw a list box, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct ListLook {
    pub(super) background: Hsla,
    /// A line of 1 px around the list.
    pub(super) border: Hsla,
    pub(super) radius: f32,
    /// Above the first row and below the last, past the rows' own margin.
    pub(super) padding_y: f32,
    /// From the list's sides, and from the next row, to what a row paints.
    pub(super) margin_x: f32,
    pub(super) margin_y: f32,
    pub(super) row_radius: f32,
    /// The least height of a row with a title alone, and of one with a description.
    pub(super) height_one: f32,
    pub(super) height_two: f32,
    /// Above and below the text at least, when it makes a row higher.
    pub(super) text_margin: f32,
    pub(super) padding_start: f32,
    pub(super) padding_end: f32,
    pub(super) title: TextLook,
    pub(super) description: TextLook,
    /// Between the title and the description.
    pub(super) text_gap: f32,
    pub(super) icon_size: f32,
    /// Between the icon and the text.
    pub(super) icon_gap: f32,
    pub(super) item: Face,
    /// The chosen row, and the same while the list has the focus.
    pub(super) chosen: Face,
    pub(super) focused: Face,
    /// A short bar of this color at the start of the chosen row, as Windows draws it.
    pub(super) pill: Option<Hsla>,
    /// Around the chosen row, when the keyboard moved the focus there.
    pub(super) ring: Option<FocusRing>,
}

impl ListLook {
    /// Gives every text the size GNOME is set to, `body`, in proportion.
    pub(super) fn set_text_size(&mut self, body: f32) {
        let scale = body / self.title.size;
        for text in [&mut self.title, &mut self.description] {
            text.size *= scale;
            text.line *= scale;
        }
    }

    /// How high a row is drawn, with a description or without.
    pub(super) fn row_height(&self, described: bool) -> f32 {
        let (least, text) = if described {
            let text = self.title.line + self.text_gap + self.description.line;
            (self.height_two, text)
        } else {
            (self.height_one, self.title.line)
        };
        least.max((text + 2. * self.text_margin).ceil())
    }
}

pub(super) fn list_look(skin: Skin, palette: Palette) -> ListLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

fn text(size: f32, line: f32) -> TextLook {
    TextLook { size, line }
}

/// A table of macOS. The kit has none, so these are `AppKit`'s colors by name and
/// estimates of its sizes.
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> ListLook {
    let Palette {
        dark,
        accent,
        accent_foreground,
        ..
    } = palette;
    let ink = if dark { white } else { black };
    // `controlBackgroundColor` and `unemphasizedSelectedContentBackgroundColor`.
    let (background, gray) = if dark {
        (solid(0x001e_1e1e), solid(0x0046_4646))
    } else {
        (solid(0x00ff_ffff), solid(0x00dc_dcdc))
    };
    let still = |background, title, description, icon| Face {
        background,
        hover: background,
        pressed: background,
        title,
        description,
        icon,
    };
    let secondary = ink(if dark { 0.55 } else { 0.5 });
    let item = still(transparent_black(), ink(0.85), secondary, ink(0.55));
    ListLook {
        background,
        border: ink(0.1),
        radius: 6.,
        padding_y: 5.,
        margin_x: 5.,
        margin_y: 0.,
        row_radius: 5.,
        height_one: 24.,
        height_two: 40.,
        text_margin: 4.,
        padding_start: 8.,
        padding_end: 8.,
        title: text(13., 16.),
        description: text(11., 14.),
        text_gap: 0.,
        icon_size: 16.,
        icon_gap: 8.,
        item,
        chosen: Face {
            background: gray,
            hover: gray,
            pressed: gray,
            ..item
        },
        focused: still(
            accent,
            accent_foreground,
            accent_foreground.opacity(0.8),
            accent_foreground,
        ),
        pill: None,
        // The focus shows in the color of the chosen row.
        ring: None,
    }
}

/// `WinUI`'s `ListViewItem`, in a card.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> ListLook {
    // `CardBackgroundFillColorDefault`, `CardStrokeColorDefault`, `TextFillColor`
    // Primary and Secondary, `SubtleFillColor` Secondary and Tertiary.
    let colors = if palette.dark {
        [
            0x0dff_ffff,
            0x1900_0000,
            0xffff_ffff,
            0xc5ff_ffff,
            0x0fff_ffff,
            0x0aff_ffff,
        ]
    } else {
        [
            0xb3ff_ffff,
            0x0f00_0000,
            0xe400_0000,
            0x9e00_0000,
            0x0900_0000,
            0x0600_0000,
        ]
    };
    let [card, stroke, primary, secondary, subtle, fainter] = colors.map(argb);
    let item = Face {
        background: transparent_black(),
        hover: subtle,
        pressed: fainter,
        title: primary,
        description: secondary,
        icon: primary,
    };
    let chosen = Face {
        background: subtle,
        hover: fainter,
        pressed: subtle,
        ..item
    };
    ListLook {
        background: card,
        border: stroke,
        // `OverlayCornerRadius`, an estimate: `ListView` has no frame.
        radius: 8.,
        padding_y: 2.,
        // The margins of `ListViewItemPresenter`'s background.
        margin_x: 4.,
        margin_y: 2.,
        row_radius: 4.,
        // `ListViewItemMinHeight` of 40, less the margins.
        height_one: 36.,
        height_two: 52.,
        text_margin: 4.,
        // The content's padding of 16 and 12, less the margin.
        padding_start: 12.,
        padding_end: 8.,
        title: text(14., 20.),
        description: text(12., 16.),
        text_gap: 0.,
        icon_size: 16.,
        icon_gap: 12.,
        item,
        chosen,
        focused: chosen,
        pill: Some(look(Skin::Windows, true, palette).rest.background),
        ring: Some(look(Skin::Windows, false, palette).focus),
    }
}

/// GTK's list in a scrolled window with a frame, with libadwaita's rows.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> ListLook {
    let Palette { dark, accent, .. } = palette;
    // `--view-bg-color` and `--view-fg-color`.
    let (view, ink) = if dark {
        (solid(0x001d_1d20), gpui::white())
    } else {
        (gpui::white(), crate::look::argb(0xcc00_0006))
    };
    // `--dim-opacity`.
    let dim = ink.opacity(0.55);
    let item = Face {
        background: transparent_black(),
        hover: ink.opacity(0.04),
        pressed: ink.opacity(0.08),
        title: ink,
        description: dim,
        icon: ink,
    };
    let chosen = Face {
        background: accent.opacity(0.25),
        hover: accent.opacity(0.32),
        pressed: accent.opacity(0.39),
        ..item
    };
    // 11 pt, GNOME's default.
    let body = 14.67;
    ListLook {
        background: view,
        // `--border-opacity`.
        border: ink.opacity(0.15),
        // `.frame` alone has square corners; only the `frame` widget rounds them.
        radius: 0.,
        padding_y: 0.,
        margin_x: 0.,
        margin_y: 0.,
        row_radius: 0.,
        // `AdwActionRow`'s 50, and the row's padding of 2.
        height_one: 54.,
        height_two: 56.,
        // The padding of 2 and the title box's margin of 6.
        text_margin: 8.,
        padding_start: 14.,
        padding_end: 14.,
        title: text(body, 20.),
        // `font-size: smaller`.
        description: text(body / 1.2, 17.),
        text_gap: 3.,
        icon_size: 16.,
        icon_gap: 12.,
        item,
        chosen,
        focused: chosen,
        pill: None,
        // Inside the row.
        ring: Some(FocusRing {
            color: accent.opacity(0.5),
            width: 2.,
            offset: -2.,
            inner: None,
        }),
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::list_look;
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
    fn the_chosen_row_stands_out() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = list_look(skin, palette(dark));
                assert_ne!(look.chosen.background, look.item.background, "{skin:?}");
                assert_eq!(look.item.title.l > 0.5, dark, "{skin:?}");
            }
        }
    }

    #[test]
    fn the_mac_shows_the_focus_in_the_chosen_row() {
        let [mac, windows, gnome] = SKINS.map(|skin| list_look(skin, palette(false)));
        assert_eq!(mac.focused.background, palette(false).accent);
        assert_ne!(mac.chosen, mac.focused);
        assert!(mac.ring.is_none());
        for look in [windows, gnome] {
            assert_eq!(look.chosen, look.focused);
            assert!(look.ring.is_some());
        }
    }

    #[test]
    fn only_windows_has_a_pill() {
        let pills = SKINS.map(|skin| list_look(skin, palette(false)).pill.is_some());
        assert_eq!(pills, [false, true, false]);
    }

    #[test]
    fn larger_text_makes_the_rows_higher() {
        let mut look = list_look(Skin::Adwaita, palette(false));
        assert!((look.row_height(true) - 56.).abs() < 0.01);
        look.set_text_size(29.34);
        assert!(look.row_height(true) > 80.);
        assert!((look.row_height(false) - 56.).abs() < 0.01);
    }
}
