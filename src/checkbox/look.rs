//! What a check box looks like in each skin. The values and where they come from are in
//! `reference/checkbox.md`: change them together.

use gpui::{FontWeight, Hsla, transparent_black};

use crate::Skin;
use crate::look::{
    DISABLED_OPACITY, FocusArea, FocusRing, Palette, argb, black, faded_on_top, look, solid, white,
};

// The marks, drawn on a grid of the mark's size, so that a unit is a pixel. GPUI takes
// only their shape: the color is the element's.

/// macOS, 16 px as the box: a check mark with a line of 1.8 px.
const MAC_CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
<path d="M4.25 8.75 6.75 11.5 11.75 4.5" fill="none" stroke="currentColor" stroke-width="1.8"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
/// macOS: a dash of 6.5 by 2 px.
const MAC_DASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
<rect x="4.75" y="7" width="6.5" height="2" rx="1" fill="currentColor"/></svg>"#;
/// Windows, 12 px: a check mark with a line of 1.5 px.
const WINDOWS_CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">
<path d="M2 6.25 4.75 9 10 3.5" fill="none" stroke="currentColor" stroke-width="1.5"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
/// Windows: a dash of 8 by 1.5 px.
const WINDOWS_DASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">
<rect x="2" y="5.25" width="8" height="1.5" rx="0.75" fill="currentColor"/></svg>"#;
/// GNOME, 14 px: a check mark with a line of 2 px.
const ADWAITA_CHECK: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14">
<path d="M2.5 7.5 5.75 10.75 11.5 3.25" fill="none" stroke="currentColor" stroke-width="2"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
/// GNOME: a bar of 12 by 4 px with round corners.
const ADWAITA_DASH: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14">
<rect x="1" y="5" width="12" height="4" rx="2" fill="currentColor"/></svg>"#;

/// The colors of a check box in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CheckboxPaint {
    pub(crate) fill: Hsla,
    pub(crate) border: Hsla,
    /// The check mark or the dash.
    pub(crate) mark: Hsla,
}

/// The colors of a box that is empty or marked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CheckboxStates {
    pub(crate) rest: CheckboxPaint,
    pub(crate) hover: CheckboxPaint,
    pub(crate) pressed: CheckboxPaint,
    pub(crate) disabled: CheckboxPaint,
}

/// Everything needed to draw one check box, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CheckboxLook {
    /// The side of the square box.
    pub(crate) size: f32,
    pub(crate) radius: f32,
    /// The width of the box's border.
    pub(crate) border: f32,
    /// The side of the square that the check mark and the dash are drawn in.
    pub(crate) mark_size: f32,
    /// The check mark, as SVG.
    pub(crate) check: &'static [u8],
    /// The dash of an indeterminate box, as SVG.
    pub(crate) dash: &'static [u8],
    /// The colors of an empty box.
    pub(crate) off: CheckboxStates,
    /// The colors of a box with a check mark or a dash.
    pub(crate) on: CheckboxStates,
    /// Between the box and the label.
    pub(crate) gap: f32,
    pub(crate) text_size: f32,
    pub(crate) text_weight: FontWeight,
    /// The height of the label's line.
    pub(crate) line_height: f32,
    pub(crate) text: Hsla,
    pub(crate) text_disabled: Hsla,
    pub(crate) focus: FocusRing,
    /// `Some` puts the ring around the whole control, label included. `None` puts it
    /// around the box.
    pub(crate) focus_around: Option<FocusArea>,
}

/// The look of a check box of `skin`, with a label or without.
pub(crate) fn checkbox_look(skin: Skin, labeled: bool, palette: Palette) -> CheckboxLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(labeled, palette),
    }
}

fn paint(fill: Hsla, border: Hsla, mark: Hsla) -> CheckboxPaint {
    CheckboxPaint { fill, border, mark }
}

/// `paint` as GNOME fades a disabled check box.
fn faded(paint: CheckboxPaint, background: Hsla) -> CheckboxPaint {
    CheckboxPaint {
        fill: paint.fill.opacity(DISABLED_OPACITY),
        border: paint.border.opacity(DISABLED_OPACITY),
        mark: faded_on_top(paint.mark, background),
    }
}

/// The values of Apple's macOS 27 UI kit (`reference/checkbox.md`).
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> CheckboxLook {
    let Palette {
        dark,
        accent,
        background,
        ..
    } = palette;
    let clear = transparent_black();
    let mark = gpui::white();
    let (ink, text, text_disabled, shade) = if dark {
        (gpui::white(), gpui::white(), white(0.25), white(0.08))
    } else {
        (
            gpui::black(),
            solid(0x0036_3636),
            solid(0x00b2_b2b2),
            black(0.07),
        )
    };
    let filled = |fill, mark| paint(fill, clear, mark);
    let empty = filled(ink.opacity(0.1), mark);
    let off = CheckboxStates {
        rest: empty,
        hover: empty,
        pressed: filled(ink.opacity(0.19), mark),
        disabled: filled(ink.opacity(0.05), mark),
    };
    let marked = filled(accent, mark);
    let on = CheckboxStates {
        rest: marked,
        hover: marked,
        pressed: filled(accent.blend(shade), mark),
        // The mark stays opaque: a clear one would show the box through it.
        disabled: filled(accent.opacity(0.45), background.blend(white(0.5))),
    };
    CheckboxLook {
        size: 16.,
        radius: 5.5,
        border: 0.,
        mark_size: 16.,
        check: MAC_CHECK,
        dash: MAC_DASH,
        off,
        on,
        gap: 5.,
        text_size: 13.,
        text_weight: FontWeight::MEDIUM,
        line_height: 16.,
        text,
        text_disabled,
        focus: look(Skin::Mac, false, palette).focus,
        focus_around: None,
    }
}

#[cfg(feature = "windows")]
fn windows(palette: Palette) -> CheckboxLook {
    let button = look(Skin::Windows, false, palette);
    // A marked box takes the colors of an accent button.
    let accent = look(Skin::Windows, true, palette);
    let clear = transparent_black();
    let colors = if palette.dark {
        [
            0x1900_0000,
            0x0bff_ffff,
            0x12ff_ffff,
            0x8bff_ffff,
            0x28ff_ffff,
        ]
    } else {
        [
            0x0600_0000,
            0x0f00_0000,
            0x1800_0000,
            0x7200_0000,
            0x3700_0000,
        ]
    };
    let [fill, fill_hover, fill_pressed, stroke, stroke_disabled] = colors.map(argb);
    let mark = accent.rest.foreground;
    let off = CheckboxStates {
        rest: paint(fill, stroke, mark),
        hover: paint(fill_hover, stroke, mark),
        pressed: paint(fill_pressed, stroke_disabled, mark),
        disabled: paint(clear, stroke_disabled, mark),
    };
    // Marked, the border has the fill's color: the fill alone draws it.
    let filled = |state: crate::look::Paint| paint(state.background, clear, state.foreground);
    let on = CheckboxStates {
        rest: filled(accent.rest),
        hover: filled(accent.hover),
        pressed: filled(accent.pressed),
        disabled: filled(accent.disabled),
    };
    CheckboxLook {
        size: 20.,
        // `ControlCornerRadius`.
        radius: 4.,
        border: 1.,
        mark_size: 12.,
        check: WINDOWS_CHECK,
        dash: WINDOWS_DASH,
        off,
        on,
        gap: 8.,
        text_size: 14.,
        text_weight: FontWeight::NORMAL,
        line_height: 20.,
        text: button.rest.foreground,
        text_disabled: button.disabled.foreground,
        focus: button.focus,
        // `FocusVisualMargin` -7,-3, around a control 32 px high, 6 more than the box on
        // each side.
        focus_around: Some(FocusArea {
            x: 7.,
            y: 9.,
            radius: 4.,
        }),
    }
}

#[cfg(feature = "adwaita")]
fn adwaita(labeled: bool, palette: Palette) -> CheckboxLook {
    let Palette {
        dark,
        accent,
        accent_foreground,
        background,
    } = palette;
    // The window's text color, which the empty box is a share of.
    let text = if dark {
        gpui::white()
    } else {
        argb(0xcc00_0006)
    };
    let clear = transparent_black();
    let ringed = |share| paint(clear, text.opacity(share), accent_foreground);
    let off = CheckboxStates {
        rest: ringed(0.15),
        hover: ringed(0.2),
        pressed: paint(text.opacity(0.25), clear, accent_foreground),
        disabled: faded(ringed(0.15), background),
    };
    let filled = |fill| paint(fill, clear, accent_foreground);
    let on = CheckboxStates {
        rest: filled(accent),
        hover: filled(accent.blend(accent_foreground.opacity(0.1))),
        pressed: filled(accent.blend(argb(0x3300_0006))),
        disabled: faded(filled(accent), background),
    };
    // The padding of `checkbutton` around its box and label, more with a label.
    let padding = if labeled { 4. } else { 3. };
    let focus = FocusRing {
        color: accent.opacity(0.5),
        width: 2.,
        offset: 0.,
        inner: None,
    };
    CheckboxLook {
        size: 20.,
        radius: 6.,
        border: 2.,
        mark_size: 14.,
        check: ADWAITA_CHECK,
        dash: ADWAITA_DASH,
        off,
        on,
        gap: 4.,
        // 11 pt, GNOME's default.
        text_size: 14.67,
        text_weight: FontWeight::NORMAL,
        line_height: 20.,
        text,
        text_disabled: text.opacity(DISABLED_OPACITY),
        focus,
        // The ring lies just inside the edge of `checkbutton`, whose radius is 9.
        focus_around: Some(FocusArea {
            x: padding,
            y: padding,
            radius: 9. - focus.width,
        }),
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::checkbox_look;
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
    fn each_skin_has_its_own_box() {
        let boxes = SKINS.map(|skin| {
            let look = checkbox_look(skin, true, palette(false));
            (look.size, look.radius, look.mark_size, look.gap)
        });
        assert_eq!(
            boxes,
            [(16., 5.5, 16., 5.), (20., 4., 12., 8.), (20., 6., 14., 4.)]
        );
    }

    #[test]
    fn each_skin_draws_marks_of_its_own() {
        let marks = SKINS.map(|skin| {
            let look = checkbox_look(skin, true, palette(false));
            let grid = format!("viewBox=\"0 0 {0} {0}\"", look.mark_size);
            for mark in [look.check, look.dash] {
                let text = std::str::from_utf8(mark).unwrap();
                assert!(text.starts_with("<svg") && text.contains(&grid), "{skin:?}");
            }
            assert_ne!(look.check, look.dash, "{skin:?}");
            (look.check, look.dash)
        });
        let [mac, windows, adwaita] = marks;
        assert!(mac != windows && windows != adwaita && adwaita != mac);
    }

    #[test]
    fn marked_differs_from_empty_and_disabled_and_pressed_from_rest() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = checkbox_look(skin, true, palette(dark));
                assert_ne!(look.on.rest, look.off.rest, "{skin:?} {dark}");
                for states in [look.off, look.on] {
                    assert_ne!(states.disabled, states.rest, "{skin:?} {dark}");
                    assert_ne!(states.pressed, states.rest, "{skin:?} {dark}");
                }
            }
        }
    }

    #[test]
    fn a_disabled_mark_hides_the_box_below_it() {
        for skin in [Skin::Mac, Skin::Adwaita] {
            for dark in [false, true] {
                let on = checkbox_look(skin, true, palette(dark)).on.disabled;
                assert!((on.mark.a - 1.).abs() < f32::EPSILON, "{skin:?} {dark}");
                assert_ne!(on.mark, on.fill, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn the_ring_is_around_the_whole_control_but_on_macos() {
        for skin in SKINS {
            let look = checkbox_look(skin, true, palette(false));
            assert_eq!(look.focus_around.is_none(), skin == Skin::Mac, "{skin:?}");
        }
        let padding = |labeled| {
            checkbox_look(Skin::Adwaita, labeled, palette(false))
                .focus_around
                .map(|area| area.x)
        };
        assert_eq!((padding(true), padding(false)), (Some(4.), Some(3.)));
    }
}
