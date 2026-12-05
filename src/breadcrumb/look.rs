//! What a breadcrumb looks like in each skin. The values and where they come from are in
//! `reference/breadcrumb.md`: change them together.

use gpui::{FontWeight, Hsla, transparent_black};

use crate::Skin;
use crate::look::{FocusRing, Palette, argb, black, look, white};

// The chevrons, drawn on a grid of their size. GPUI takes only their shape.

/// macOS, 10 px.
const MAC_CHEVRON: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
<path d="M3.5 2 6.5 5 3.5 8" fill="none" stroke="currentColor" stroke-width="1.25"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
/// Windows, 12 px.
const WINDOWS_CHEVRON: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">
<path d="M4 2 8 6 4 10" fill="none" stroke="currentColor" stroke-width="1"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

/// What stands between two items.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Separator {
    /// A chevron as SVG, in a square of this side.
    Chevron(&'static [u8], f32),
    /// The text "/", in the font of the items.
    Slash,
}

/// The colors of an item in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ItemPaint {
    pub(crate) text: Hsla,
    pub(crate) background: Hsla,
}

/// The colors of an item before the current one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ItemStates {
    pub(crate) rest: ItemPaint,
    pub(crate) hover: ItemPaint,
    pub(crate) pressed: ItemPaint,
    pub(crate) disabled: ItemPaint,
}

/// A box behind the whole path.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bar {
    pub(crate) background: Hsla,
    pub(crate) radius: f32,
    pub(crate) padding: f32,
}

/// Everything needed to draw one breadcrumb, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BreadcrumbLook {
    pub(crate) text_size: f32,
    pub(crate) text_weight: FontWeight,
    pub(crate) item_height: f32,
    /// The padding left and right of an item's text.
    pub(crate) item_padding: f32,
    pub(crate) item_radius: f32,
    /// Between an item and a separator.
    pub(crate) gap: f32,
    pub(crate) separator: Separator,
    pub(crate) separator_color: Hsla,
    /// The padding left and right of a separator.
    pub(crate) separator_padding: f32,
    pub(crate) link: ItemStates,
    /// The text of the last item.
    pub(crate) current: Hsla,
    pub(crate) bar: Option<Bar>,
    pub(crate) focus: FocusRing,
}

pub(crate) fn breadcrumb_look(skin: Skin, palette: Palette) -> BreadcrumbLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

fn paint(text: Hsla, background: Hsla) -> ItemPaint {
    ItemPaint { text, background }
}

/// Estimates: Apple publishes no values for these (`reference/breadcrumb.md`).
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> BreadcrumbLook {
    let (current, muted) = if palette.dark {
        (white(0.85), white(0.55))
    } else {
        (black(0.85), black(0.5))
    };
    let clear = transparent_black();
    BreadcrumbLook {
        text_size: 13.,
        text_weight: FontWeight::NORMAL,
        item_height: 20.,
        item_padding: 2.,
        item_radius: 4.,
        gap: 4.,
        separator: Separator::Chevron(MAC_CHEVRON, 10.),
        separator_color: muted,
        separator_padding: 0.,
        link: ItemStates {
            rest: paint(muted, clear),
            hover: paint(muted, clear),
            pressed: paint(current, clear),
            disabled: paint(muted.opacity(0.5), clear),
        },
        current,
        bar: None,
        focus: look(Skin::Mac, false, palette).focus,
    }
}

#[cfg(feature = "windows")]
fn windows(palette: Palette) -> BreadcrumbLook {
    // `TextFillColor` Primary, Secondary, Tertiary and Disabled.
    let colors = if palette.dark {
        [0xffff_ffff, 0xc5ff_ffff, 0x87ff_ffff, 0x5dff_ffff]
    } else {
        [0xe400_0000, 0x9e00_0000, 0x7200_0000, 0x5c00_0000]
    };
    let [primary, secondary, tertiary, disabled] = colors.map(argb);
    let clear = transparent_black();
    BreadcrumbLook {
        text_size: 14.,
        text_weight: FontWeight::NORMAL,
        // A line of 20 px with the padding 3 above and below.
        item_height: 26.,
        item_padding: 1.,
        // `ControlCornerRadius`.
        item_radius: 4.,
        gap: 0.,
        separator: Separator::Chevron(WINDOWS_CHEVRON, 12.),
        separator_color: primary,
        separator_padding: 2.,
        link: ItemStates {
            rest: paint(primary, clear),
            hover: paint(secondary, clear),
            pressed: paint(tertiary, clear),
            disabled: paint(disabled, clear),
        },
        current: primary,
        bar: None,
        // The button's ring ends 3 px out, as `FocusVisualMargin` -3 does here.
        focus: look(Skin::Windows, false, palette).focus,
    }
}

#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> BreadcrumbLook {
    // The window's text color, which the fills are shares of.
    let text = if palette.dark {
        gpui::white()
    } else {
        argb(0xcc00_0006)
    };
    // `--dim-opacity`.
    let dim = text.opacity(0.55);
    let clear = transparent_black();
    BreadcrumbLook {
        // 11 pt, GNOME's default.
        text_size: 14.67,
        text_weight: FontWeight::BOLD,
        item_height: 28.,
        item_padding: 10.,
        item_radius: 7.,
        // The margin of a path button.
        gap: 3.,
        separator: Separator::Slash,
        separator_color: dim,
        separator_padding: 0.,
        link: ItemStates {
            rest: paint(dim, clear),
            hover: paint(text, text.opacity(0.15)),
            pressed: paint(text, text.opacity(0.3)),
            disabled: paint(dim.opacity(0.5), clear),
        },
        current: text,
        bar: Some(Bar {
            background: text.opacity(0.1),
            radius: 9.,
            padding: 3.,
        }),
        // Inside the item.
        focus: FocusRing {
            color: palette.accent.opacity(0.5),
            width: 2.,
            offset: -2.,
            inner: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::{Separator, breadcrumb_look};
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
    fn each_skin_has_its_own_separator() {
        let [mac, windows, adwaita] =
            SKINS.map(|skin| breadcrumb_look(skin, palette(false)).separator);
        assert_eq!(adwaita, Separator::Slash);
        assert!(matches!(mac, Separator::Chevron(_, 10.)));
        assert!(matches!(windows, Separator::Chevron(_, 12.)));
        assert_ne!(mac, windows);
    }

    #[test]
    fn only_windows_writes_every_item_alike() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = breadcrumb_look(skin, palette(dark));
                let alike = look.link.rest.text == look.current;
                assert_eq!(alike, skin == Skin::Windows, "{skin:?} {dark}");
                assert_ne!(look.link.pressed, look.link.rest, "{skin:?} {dark}");
                assert_ne!(look.link.disabled, look.link.rest, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn only_gnome_has_a_bar() {
        for skin in SKINS {
            let look = breadcrumb_look(skin, palette(false));
            assert_eq!(look.bar.is_some(), skin == Skin::Adwaita, "{skin:?}");
        }
    }
}
