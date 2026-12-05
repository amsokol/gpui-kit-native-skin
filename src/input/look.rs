//! What a text field looks like in each skin. The values and where they come from are in
//! `reference/input.md`: change them together.

use gpui::{FontWeight, Hsla, transparent_black};

use crate::Skin;
use crate::look::{FocusRing, Palette, look};
#[cfg(feature = "windows")]
use crate::look::{argb, solid};
#[cfg(feature = "macos")]
use crate::look::{black, white};

/// The colors of a field in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FieldPaint {
    pub(crate) background: Hsla,
    pub(crate) text: Hsla,
    pub(crate) placeholder: Hsla,
    /// The line of 1 px around the field.
    pub(crate) border: Hsla,
    /// A line along the bottom, over the border: how thick, and its color.
    pub(crate) underline: Option<(f32, Hsla)>,
}

/// Everything needed to draw one text field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct InputLook {
    pub(crate) height: f32,
    pub(crate) radius: f32,
    /// From the field's edge to its text.
    pub(crate) padding_left: f32,
    pub(crate) padding_right: f32,
    pub(crate) text_size: f32,
    pub(crate) text_weight: FontWeight,
    /// How far past the field's edge its border lies.
    pub(crate) border_outset: f32,
    pub(crate) selection: Hsla,
    pub(crate) caret: Hsla,
    pub(crate) rest: FieldPaint,
    pub(crate) hover: FieldPaint,
    pub(crate) focused: FieldPaint,
    /// The colors as they are seen: the text's include the fading that GPUI Kit's field
    /// adds, and are at most half opaque so that it can be undone.
    pub(crate) disabled: FieldPaint,
    /// The ring of a field with focus.
    pub(crate) ring: Option<FocusRing>,
    /// A line of 1 px just inside the edge of a field with focus.
    pub(crate) focus_edge: Option<Hsla>,
}

impl InputLook {
    /// The height of a line in a field of several, in whole pixels.
    pub(crate) fn line_height(&self) -> f32 {
        (self.text_size * 1.3).round()
    }

    /// From the edge of a field of several lines to its first and last, so that one line
    /// of it is as tall as a field of one.
    pub(crate) fn padding_vertical(&self) -> f32 {
        ((self.height - self.line_height()) / 2.).max(0.)
    }
}

/// The look of a text field of `skin`.
pub(crate) fn input_look(skin: Skin, palette: Palette) -> InputLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

/// The values of Apple's macOS 27 UI kit.
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> InputLook {
    let Palette { dark, accent, .. } = palette;
    let (background, text, placeholder, border, disabled_text, disabled_border) = if dark {
        let background = crate::look::solid(0x001e_1e1e);
        (
            background,
            gpui::white(),
            white(0.54),
            white(0.04),
            white(0.25),
            white(0.04),
        )
    } else {
        (
            gpui::white(),
            black(0.85),
            black(0.55),
            black(0.05),
            black(0.25),
            black(0.04),
        )
    };
    let rest = FieldPaint {
        background,
        text,
        placeholder,
        border,
        underline: None,
    };
    let button = look(Skin::Mac, false, palette).metrics;
    InputLook {
        height: button.height,
        radius: button.radius,
        padding_left: 6.,
        padding_right: 6.,
        text_size: button.text_size,
        text_weight: button.text_weight,
        border_outset: 1.,
        // The kit shows no selected text: an estimate.
        selection: accent.opacity(0.3),
        caret: accent,
        rest,
        hover: rest,
        focused: rest,
        disabled: FieldPaint {
            background: background.opacity(0.5),
            text: disabled_text,
            placeholder: disabled_text,
            border: disabled_border,
            underline: None,
        },
        ring: Some(FocusRing {
            color: accent.opacity(0.5),
            width: 3.5,
            offset: 0.,
            inner: None,
        }),
        focus_edge: Some(accent.opacity(0.5)),
    }
}

/// The values of `WinUI`'s `TextBox`.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> InputLook {
    let Palette { dark, accent, .. } = palette;
    let [
        rest_background,
        hover_background,
        focused_background,
        disabled_background,
        text,
        disabled_text,
        placeholder,
        stroke,
        bottom,
    ] = if dark {
        [
            argb(0x0fff_ffff),
            argb(0x15ff_ffff),
            argb(0xb31e_1e1e),
            argb(0x0bff_ffff),
            solid(0x00ff_ffff),
            argb(0x5dff_ffff),
            argb(0xc5ff_ffff),
            argb(0x12ff_ffff),
            argb(0x8bff_ffff),
        ]
    } else {
        [
            argb(0xb3ff_ffff),
            argb(0x80f9_f9f9),
            argb(0xffff_ffff),
            argb(0x4df9_f9f9),
            argb(0xe400_0000),
            argb(0x5c00_0000),
            argb(0x9e00_0000),
            argb(0x0f00_0000),
            argb(0x7200_0000),
        ]
    };
    let rest = FieldPaint {
        background: rest_background,
        text,
        placeholder,
        border: stroke,
        underline: Some((1., bottom)),
    };
    let button = look(Skin::Windows, false, palette).metrics;
    InputLook {
        height: button.height,
        radius: button.radius,
        // The border and the padding of 10 and 6.
        padding_left: 11.,
        padding_right: 7.,
        text_size: button.text_size,
        text_weight: button.text_weight,
        border_outset: 0.,
        // Windows fills it with the accent and writes in white. GPUI Kit's field keeps
        // the text's color, so the fill lets the text be read.
        selection: accent.opacity(0.4),
        caret: text,
        rest,
        hover: FieldPaint {
            background: hover_background,
            ..rest
        },
        focused: FieldPaint {
            background: focused_background,
            underline: Some((2., accent)),
            ..rest
        },
        disabled: FieldPaint {
            background: disabled_background,
            text: disabled_text,
            placeholder: disabled_text,
            border: stroke,
            underline: None,
        },
        ring: None,
        focus_edge: None,
    }
}

/// The values of libadwaita's entry.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> InputLook {
    let button = look(Skin::Adwaita, false, palette);
    let text = button.rest.foreground;
    let rest = FieldPaint {
        background: button.rest.background,
        text,
        placeholder: text.opacity(0.55),
        border: transparent_black(),
        underline: None,
    };
    let faded = |color: Hsla| color.opacity(button.disabled_opacity);
    InputLook {
        height: button.metrics.height,
        radius: button.metrics.radius,
        padding_left: 9.,
        padding_right: 9.,
        text_size: button.metrics.text_size,
        text_weight: FontWeight::NORMAL,
        border_outset: 0.,
        selection: palette.accent.opacity(0.3),
        caret: text,
        rest,
        hover: rest,
        focused: rest,
        // libadwaita fades the whole entry; each part of it takes its share here.
        disabled: FieldPaint {
            background: faded(rest.background),
            text: faded(rest.text),
            placeholder: faded(rest.placeholder),
            ..rest
        },
        ring: Some(FocusRing {
            offset: -2.,
            ..button.focus
        }),
        focus_edge: None,
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::input_look;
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
    fn each_skin_has_its_own_height_and_radius() {
        let shapes = SKINS.map(|skin| {
            let look = input_look(skin, palette(false));
            (look.height, look.radius)
        });
        assert_eq!(shapes, [(24., 6.), (32., 4.), (34., 9.)]);
    }

    #[test]
    fn the_placeholder_is_fainter_than_the_text() {
        for skin in SKINS {
            for dark in [false, true] {
                let rest = input_look(skin, palette(dark)).rest;
                assert!(rest.placeholder.a < rest.text.a, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn a_disabled_field_looks_disabled() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = input_look(skin, palette(dark));
                assert!(look.disabled.text.a < look.rest.text.a, "{skin:?} {dark}");
                // More opaque, and the fading of GPUI Kit's field could not be undone.
                assert!(look.disabled.text.a <= 0.5, "{skin:?} {dark}");
                assert!(look.disabled.placeholder.a <= 0.5, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn only_windows_marks_focus_with_a_line_at_the_bottom() {
        for dark in [false, true] {
            let accent = palette(dark).accent;
            let looks = SKINS.map(|skin| input_look(skin, palette(dark)));
            let underlines = looks.map(|look| look.focused.underline);
            assert_eq!(underlines, [None, Some((2., accent)), None]);
            let rings = looks.map(|look| look.ring.is_some());
            assert_eq!(rings, [true, false, true]);
        }
    }
}
