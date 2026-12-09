//! What the buttons of a number field look like in each skin, and where they stand. The
//! values and where they come from are in `reference/number-input.md`: change them
//! together.

use gpui::{Hsla, transparent_black};

use crate::Skin;
use crate::look::Palette;
#[cfg(feature = "windows")]
use crate::look::argb;
#[cfg(feature = "macos")]
use crate::look::{black, white};

// The glyphs, drawn on a grid of their size. GPUI takes only their shape.

/// macOS, 10 px.
#[cfg(feature = "macos")]
const MAC_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
<path d="M2 6.5 5 3.5 8 6.5" fill="none" stroke="currentColor" stroke-width="1.5"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
#[cfg(feature = "macos")]
const MAC_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
<path d="M2 3.5 5 6.5 8 3.5" fill="none" stroke="currentColor" stroke-width="1.5"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
/// Windows, 12 px.
#[cfg(feature = "windows")]
const WINDOWS_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">
<path d="M2 8 6 4 10 8" fill="none" stroke="currentColor" stroke-width="1"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
#[cfg(feature = "windows")]
const WINDOWS_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">
<path d="M2 4 6 8 10 4" fill="none" stroke="currentColor" stroke-width="1"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
/// GNOME, 16 px: a plus and a minus.
#[cfg(feature = "adwaita")]
const ADWAITA_UP: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
<path d="M3 8H13M8 3V13" fill="none" stroke="currentColor" stroke-width="2"
stroke-linecap="round"/></svg>"#;
#[cfg(feature = "adwaita")]
const ADWAITA_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
<path d="M3 8H13" fill="none" stroke="currentColor" stroke-width="2"
stroke-linecap="round"/></svg>"#;

/// Where the two buttons stand.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Arrangement {
    /// Apart from the field, `gap` from it: up over down, with a short line between.
    Stepper {
        gap: f32,
        line_width: f32,
        line: Hsla,
    },
    /// In the end of the field: up then down, with `margin` around them.
    Spinners { margin: f32 },
    /// In the end of the field and as high as it: down then up, each after a line.
    Divided { line: Hsla },
}

/// The colors of a button in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct StepPaint {
    pub(crate) fill: Hsla,
    pub(crate) glyph: Hsla,
}

/// Everything needed to draw the buttons of one number field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct StepperLook {
    pub(crate) arrangement: Arrangement,
    /// Whether a button is disabled while a step that way would not move the value, at the
    /// end of the range.
    pub(crate) stops_at_bounds: bool,
    /// From the field's edge to its text, in place of that of a field of text.
    pub(crate) padding_left: f32,
    pub(crate) width: f32,
    /// Of one button. Those of [`Arrangement::Divided`] take the field's.
    pub(crate) height: f32,
    pub(crate) radius: f32,
    pub(crate) up: &'static [u8],
    pub(crate) down: &'static [u8],
    pub(crate) glyph_size: f32,
    pub(crate) rest: StepPaint,
    pub(crate) hover: StepPaint,
    pub(crate) pressed: StepPaint,
    pub(crate) disabled: StepPaint,
}

/// The look of the buttons of a number field of `skin`.
pub(crate) fn stepper_look(skin: Skin, palette: Palette) -> StepperLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

/// The stepper of Apple's macOS 27 UI kit, regular size.
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> StepperLook {
    let (ink, rest_share, glyph, line): (fn(f32) -> Hsla, _, _, _) = if palette.dark {
        (white, 0.07, gpui::white(), white(0.15))
    } else {
        (black, 0.08, black(0.85), black(0.15))
    };
    let rest = StepPaint {
        fill: ink(rest_share),
        glyph,
    };
    StepperLook {
        arrangement: Arrangement::Stepper {
            // The kit shows no field beside a stepper: an estimate.
            gap: 4.,
            line_width: 14.,
            line,
        },
        // NSStepper has no source that says it does.
        stops_at_bounds: false,
        padding_left: 6.,
        width: 20.,
        height: 12.,
        // The kit gives none: that of a button.
        radius: 6.,
        up: MAC_UP,
        down: MAC_DOWN,
        glyph_size: 10.,
        rest,
        hover: rest,
        pressed: StepPaint {
            fill: ink(0.16),
            glyph,
        },
        disabled: StepPaint {
            fill: ink(0.04),
            glyph: ink(0.25),
        },
    }
}

/// The inline spin buttons of `WinUI`'s `NumberBox`.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> StepperLook {
    let [
        hover,
        pressed,
        disabled_fill,
        glyph,
        pressed_glyph,
        disabled_glyph,
    ] = if palette.dark {
        [
            argb(0x0fff_ffff),
            argb(0x0aff_ffff),
            argb(0x0bff_ffff),
            argb(0xc5ff_ffff),
            argb(0x87ff_ffff),
            argb(0x5dff_ffff),
        ]
    } else {
        [
            argb(0x0900_0000),
            argb(0x0600_0000),
            argb(0x4df9_f9f9),
            argb(0x9e00_0000),
            argb(0x7200_0000),
            argb(0x5c00_0000),
        ]
    };
    let paint = |fill, glyph| StepPaint { fill, glyph };
    StepperLook {
        arrangement: Arrangement::Spinners { margin: 4. },
        stops_at_bounds: true,
        padding_left: 11.,
        width: 32.,
        // The field's 32 px less the margins.
        height: 24.,
        radius: 4.,
        up: WINDOWS_UP,
        down: WINDOWS_DOWN,
        glyph_size: 12.,
        rest: paint(transparent_black(), glyph),
        hover: paint(hover, glyph),
        pressed: paint(pressed, pressed_glyph),
        disabled: paint(disabled_fill, disabled_glyph),
    }
}

/// The buttons of libadwaita's spin button.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> StepperLook {
    let button = crate::look::look(Skin::Adwaita, false, palette);
    let text = button.rest.foreground;
    let paint = |share: f32| StepPaint {
        fill: text.opacity(share),
        glyph: text,
    };
    StepperLook {
        arrangement: Arrangement::Divided {
            line: text.opacity(0.1),
        },
        stops_at_bounds: true,
        padding_left: 6.,
        // 22 px, the padding of an image button, 5 px each side, and the line.
        width: 33.,
        height: button.metrics.height,
        radius: button.metrics.radius,
        up: ADWAITA_UP,
        down: ADWAITA_DOWN,
        glyph_size: 16.,
        rest: paint(0.),
        hover: paint(0.07),
        pressed: paint(0.16),
        disabled: StepPaint {
            fill: transparent_black(),
            glyph: text.opacity(button.disabled_opacity),
        },
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::{Arrangement, stepper_look};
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
    fn each_skin_has_its_own_buttons() {
        let sizes = SKINS.map(|skin| {
            let look = stepper_look(skin, palette(false));
            (look.width, look.height)
        });
        assert_eq!(sizes, [(20., 12.), (32., 24.), (33., 34.)]);
    }

    #[test]
    fn each_skin_places_them_its_own_way() {
        let [mac, windows, adwaita] =
            SKINS.map(|skin| stepper_look(skin, palette(false)).arrangement);
        assert!(matches!(mac, Arrangement::Stepper { .. }), "{mac:?}");
        assert!(
            matches!(windows, Arrangement::Spinners { .. }),
            "{windows:?}"
        );
        assert!(
            matches!(adwaita, Arrangement::Divided { .. }),
            "{adwaita:?}"
        );
    }

    #[test]
    fn only_the_mac_keeps_its_buttons_at_the_end_of_the_range() {
        let ends = SKINS.map(|skin| stepper_look(skin, palette(false)).stops_at_bounds);
        assert_eq!(ends, [false, true, true]);
    }

    #[test]
    fn pressed_and_disabled_buttons_differ_from_those_at_rest() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = stepper_look(skin, palette(dark));
                assert_ne!(look.rest, look.pressed, "{skin:?} {dark}");
                assert!(look.disabled.glyph.a < look.rest.glyph.a, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn only_the_mac_has_no_hover() {
        for dark in [false, true] {
            let hovers = SKINS.map(|skin| {
                let look = stepper_look(skin, palette(dark));
                look.hover != look.rest
            });
            assert_eq!(hovers, [false, true, true]);
        }
    }
}
