//! What a tooltip looks like in each skin and where it appears. The values and where
//! they come from are in `reference/tooltip.md`: change them together.

use gpui::Hsla;

use crate::Skin;
use crate::look::{Palette, argb, black, solid, white};

/// Where a tooltip appears, with the gap to what it is placed by. Without room there, it
/// goes to the opposite side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Place {
    /// Below the pointer, starting at it.
    BelowPointer(f32),
    /// Above the pointer, centered on it.
    AbovePointer(f32),
    /// Below the control, centered on it.
    BelowControl(f32),
}

/// The width past which the text wraps.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum MaxWidth {
    /// Of the whole tooltip.
    Pixels(f32),
    /// Of the text, in characters of an average width, as GTK counts it.
    Chars(f32),
}

/// Everything needed to draw and place a tooltip, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct TooltipLook {
    pub(crate) background: Hsla,
    pub(crate) foreground: Hsla,
    /// A line of 1 px around it.
    pub(crate) border: Hsla,
    pub(crate) radius: f32,
    pub(crate) padding_x: f32,
    pub(crate) padding_top: f32,
    pub(crate) padding_bottom: f32,
    pub(crate) text_size: f32,
    pub(crate) max_width: MaxWidth,
    /// The color of a soft shadow under it.
    pub(crate) shadow: Option<Hsla>,
    pub(crate) place: Place,
}

pub(crate) fn tooltip_look(skin: Skin, palette: Palette) -> TooltipLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(),
    }
}

/// Estimates: Apple publishes no values for these (`reference/tooltip.md`).
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> TooltipLook {
    let (background, foreground, border) = if palette.dark {
        (solid(0x002b_2b2b), white(0.85), white(0.1))
    } else {
        (solid(0x00f6_f6f6), black(0.85), black(0.1))
    };
    TooltipLook {
        background,
        foreground,
        border,
        radius: 5.,
        padding_x: 7.,
        padding_top: 3.,
        padding_bottom: 3.,
        text_size: 11.,
        max_width: MaxWidth::Pixels(300.),
        shadow: Some(black(0.15)),
        place: Place::BelowPointer(20.),
    }
}

#[cfg(feature = "windows")]
fn windows(palette: Palette) -> TooltipLook {
    let (background, foreground, border) = if palette.dark {
        (solid(0x002c_2c2c), argb(0xffff_ffff), argb(0x3300_0000))
    } else {
        (solid(0x00f9_f9f9), argb(0xe400_0000), argb(0x0f00_0000))
    };
    TooltipLook {
        background,
        foreground,
        border,
        radius: 4.,
        padding_x: 9.,
        padding_top: 6.,
        padding_bottom: 8.,
        text_size: 12.,
        max_width: MaxWidth::Pixels(320.),
        shadow: None,
        // The gap is an estimate.
        place: Place::AbovePointer(12.),
    }
}

/// The same in light and dark.
#[cfg(feature = "adwaita")]
fn adwaita() -> TooltipLook {
    TooltipLook {
        background: argb(0xcc00_0006),
        foreground: white(1.),
        border: white(0.1),
        radius: 9.,
        padding_x: 10.,
        padding_top: 6.,
        padding_bottom: 6.,
        // 11 pt, GNOME's default.
        text_size: 14.67,
        max_width: MaxWidth::Chars(50.),
        shadow: None,
        place: Place::BelowControl(4.),
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::{MaxWidth, tooltip_look};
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
    fn each_skin_has_its_own_shape() {
        let shapes = SKINS.map(|skin| {
            let look = tooltip_look(skin, palette(false));
            (look.radius, look.padding_x, look.text_size, look.max_width)
        });
        assert_eq!(
            shapes,
            [
                (5., 7., 11., MaxWidth::Pixels(300.)),
                (4., 9., 12., MaxWidth::Pixels(320.)),
                (9., 10., 14.67, MaxWidth::Chars(50.)),
            ]
        );
    }

    #[test]
    fn only_gnome_is_the_same_in_both_themes() {
        for skin in SKINS {
            let same = tooltip_look(skin, palette(false)) == tooltip_look(skin, palette(true));
            assert_eq!(same, skin == Skin::Adwaita, "{skin:?}");
        }
    }
}
