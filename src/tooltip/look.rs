//! What a tooltip looks like in each skin and where it appears. The values and where
//! they come from are in `reference/tooltip.md`: change them together.

use gpui::{Bounds, FontWeight, Hsla, Pixels, Point, point, px, size, transparent_black};

use crate::Skin;
use crate::look::{Palette, argb, black, solid, white};
use crate::switch::look::ThumbShadow;

/// Where a tooltip appears, with the gap to what it is placed by. Without room there, it
/// goes to the opposite side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Place {
    /// Below the pointer, starting at it.
    BelowPointer(f32),
    /// Above the pointer, centered on it.
    AbovePointer(f32),
    /// Below what [`gtk_anchor`] gives, centered on it.
    BelowControl,
}

/// How GTK places a tooltip: `gtk_tooltip_position`.
mod gtk {
    /// The control is grown by this on every side: `MAX (4, cursor_size - 32)`, which
    /// is 4 for GNOME's 24 px pointer.
    pub(super) const PADDING: f32 = 4.;
    /// The pointer's own rectangle starts this far left of and above its place.
    pub(super) const POINTER_INSET: f32 = 4.;
    /// Past this height of the grown control, the pointer alone places the tooltip.
    pub(super) const MAX_HEIGHT: f32 = 56.;
    /// The farthest the middle of the tooltip is from the pointer, along the control.
    pub(super) const MAX_X_DISTANCE: f32 = 32.;
    /// GNOME's default pointer size: the system's is not read.
    pub(super) const CURSOR_SIZE: f32 = 24.;
}

/// What a GNOME tooltip is placed below, from the bounds of its control, if they are
/// known, and the place of the pointer.
pub(crate) fn gtk_anchor(
    control: Option<Bounds<Pixels>>,
    pointer: Point<Pixels>,
) -> Bounds<Pixels> {
    match control.map(|control| control.dilate(px(gtk::PADDING))) {
        Some(mut grown) if grown.size.height <= px(gtk::MAX_HEIGHT) => {
            let distance = pointer.x - grown.center().x;
            let farthest = px(gtk::MAX_X_DISTANCE);
            // Along a wide control, toward the pointer.
            grown.origin.x += distance - distance.clamp(-farthest, farthest);
            grown
        }
        // Without a control, or for a high one: the pointer's own rectangle.
        _ => Bounds::new(
            point(
                pointer.x - px(gtk::POINTER_INSET),
                pointer.y - px(gtk::POINTER_INSET),
            ),
            size(px(gtk::CURSOR_SIZE), px(gtk::CURSOR_SIZE)),
        ),
    }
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
    pub(crate) text_weight: FontWeight,
    pub(crate) max_width: MaxWidth,
    /// The shadows under it.
    pub(crate) shadows: [Option<ThumbShadow>; 2],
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

/// The values of Apple's macOS 27 UI kit; the width and the place are estimates
/// (`reference/tooltip.md`).
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> TooltipLook {
    let (background, foreground, border) = if palette.dark {
        (solid(0x0026_2626), white(0.96), white(0.15))
    } else {
        (solid(0x00e7_e7e7), solid(0x004c_4c4c), transparent_black())
    };
    let shadow = |alpha, offset_y, blur| {
        Some(ThumbShadow {
            color: black(alpha),
            offset_y,
            blur,
        })
    };
    TooltipLook {
        background,
        foreground,
        border,
        radius: 0.,
        // With the border of 1 px around them, 6 and 3 as in the kit.
        padding_x: 5.,
        padding_top: 2.,
        padding_bottom: 2.,
        text_size: 11.,
        text_weight: FontWeight::MEDIUM,
        max_width: MaxWidth::Pixels(300.),
        shadows: [shadow(0.2, 2., 8.), shadow(0.4, 0., 2.)],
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
        text_weight: FontWeight::NORMAL,
        max_width: MaxWidth::Pixels(320.),
        shadows: [None, None],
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
        text_weight: FontWeight::NORMAL,
        max_width: MaxWidth::Chars(50.),
        shadows: [None, None],
        place: Place::BelowControl,
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Bounds, Pixels, point, px, rgb, size};

    use super::{MaxWidth, gtk_anchor, tooltip_look};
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
                (0., 5., 11., MaxWidth::Pixels(300.)),
                (4., 9., 12., MaxWidth::Pixels(320.)),
                (9., 10., 14.67, MaxWidth::Chars(50.)),
            ]
        );
    }

    fn rectangle(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    #[test]
    fn gnome_grows_the_control_by_4_px() {
        let control = Some(rectangle(100., 100., 60., 34.));
        assert_eq!(
            gtk_anchor(control, point(px(130.), px(110.))),
            rectangle(96., 96., 68., 42.)
        );
    }

    #[test]
    fn gnome_stays_by_the_pointer_along_a_wide_control() {
        // The grown control is 408 px wide, its middle at 300.
        let control = Some(rectangle(100., 100., 400., 34.));
        // Within 32 px of the middle, it stays; farther, it follows.
        for (pointer, left) in [
            (300., 96.),
            (332., 96.),
            (268., 96.),
            (450., 214.),
            (110., -62.),
        ] {
            assert_eq!(
                gtk_anchor(control, point(px(pointer), px(110.))),
                rectangle(left, 96., 408., 42.),
                "{pointer}"
            );
        }
    }

    #[test]
    fn gnome_takes_the_pointer_for_a_high_control_and_for_none() {
        let pointer = point(px(200.), px(150.));
        let at_pointer = rectangle(196., 146., 24., 24.);
        // 48 px is the highest that still counts, as GTK grows it to 56.
        assert_eq!(
            gtk_anchor(Some(rectangle(100., 100., 200., 48.)), pointer),
            rectangle(96., 96., 208., 56.)
        );
        assert_eq!(
            gtk_anchor(Some(rectangle(100., 100., 200., 49.)), pointer),
            at_pointer
        );
        assert_eq!(gtk_anchor(None, pointer), at_pointer);
    }

    #[test]
    fn only_the_mac_has_shadows() {
        let shadows = SKINS.map(|skin| {
            let look = tooltip_look(skin, palette(false));
            look.shadows.iter().flatten().count()
        });
        assert_eq!(shadows, [2, 0, 0]);
    }

    #[test]
    fn only_gnome_is_the_same_in_both_themes() {
        for skin in SKINS {
            let same = tooltip_look(skin, palette(false)) == tooltip_look(skin, palette(true));
            assert_eq!(same, skin == Skin::Adwaita, "{skin:?}");
        }
    }
}
