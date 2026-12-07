//! What a segmented toggle group looks like in each skin. The values and where they come
//! from are in `reference/toggle-group.md`: change them together.

use gpui::{BoxShadow, FontWeight, Hsla, point, px, rgb, transparent_black};

use crate::Skin;
use crate::look::{FocusRing, Paint, Palette, Side, argb, black, look, solid, white};

/// The colors of a segment, on or off, in each state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct States {
    pub(crate) rest: Paint,
    pub(crate) hover: Paint,
    pub(crate) pressed: Paint,
    pub(crate) disabled: Paint,
}

/// Windows fills a plate inside the segment under the pointer, not the whole segment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Plate {
    /// From the top, the bottom and the ends of the group.
    pub(crate) outer: f32,
    /// From a neighbor.
    pub(crate) inner: f32,
}

/// The short line Windows draws at the bottom of a segment that is on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Pill {
    pub(crate) width: f32,
    pub(crate) height: f32,
    /// From the bottom of the segment, inside its border.
    pub(crate) bottom: f32,
    pub(crate) rest: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) pressed: Hsla,
}

/// The line between two segments that are off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Separator {
    pub(crate) color: Hsla,
    pub(crate) disabled: Hsla,
    pub(crate) height: f32,
}

/// Everything needed to draw one segmented group.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SegmentedLook {
    pub(crate) track: Hsla,
    pub(crate) track_disabled: Hsla,
    /// A line of 1 px around the track, under the segments.
    pub(crate) track_border: Option<Hsla>,
    pub(crate) radius: f32,
    /// From the track's edge to its segments.
    pub(crate) padding: f32,
    /// Between two segments.
    pub(crate) gap: f32,
    /// Whether all segments are as wide as the widest.
    pub(crate) equal: bool,
    /// The height of a segment.
    pub(crate) height: f32,
    pub(crate) segment_radius: f32,
    pub(crate) border: f32,
    /// The padding left and right of a segment with text.
    pub(crate) segment_padding: f32,
    /// The least width of a segment, which one with an icon alone has.
    pub(crate) min_width: f32,
    /// Between the icon and the label.
    pub(crate) content_gap: f32,
    pub(crate) text_size: f32,
    pub(crate) text_weight: FontWeight,
    pub(crate) icon_size: f32,
    pub(crate) off: States,
    pub(crate) on: States,
    /// The opacity of a whole disabled segment.
    pub(crate) disabled_opacity: f32,
    /// A second line over the border of a segment that is on.
    pub(crate) edge: Option<(Side, Hsla)>,
    /// The shadow of an enabled segment that is on.
    pub(crate) shadow: Vec<BoxShadow>,
    pub(crate) plate: Option<Plate>,
    pub(crate) pill: Option<Pill>,
    pub(crate) separator: Option<Separator>,
    pub(crate) focus: FocusRing,
}

/// The look of a segmented group of `skin`.
pub(crate) fn segmented_look(skin: Skin, palette: Palette) -> SegmentedLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

/// Between the buttons of a group that is not segmented.
pub(crate) fn button_gap(skin: Skin) -> f32 {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => 8.,
        #[cfg(feature = "windows")]
        Skin::Windows => 8.,
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => 6.,
    }
}

fn paint(background: Hsla, foreground: Hsla) -> Paint {
    Paint {
        background,
        foreground,
        border: transparent_black(),
    }
}

/// The "Segmented Controls" of Apple's macOS 27 UI kit, in the content area.
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> SegmentedLook {
    let Palette {
        dark,
        accent,
        accent_foreground,
        ..
    } = palette;
    let clear = transparent_black();
    let (fill, text, faded, line, shade, pressed_shade): (fn(f32) -> Hsla, _, _, _, _, _) = if dark
    {
        (
            white,
            gpui::white(),
            white(0.25),
            solid(0x0026_2626),
            white(0.04),
            white(0.14),
        )
    } else {
        (
            black,
            solid(0x0036_3636),
            solid(0x00b2_b2b2),
            solid(0x00e6_e6e6),
            black(0.03),
            black(0.15),
        )
    };
    let rest = paint(clear, text);
    let chosen = accent.blend(shade);
    let on = paint(chosen, accent_foreground);
    SegmentedLook {
        track: fill(0.08),
        track_disabled: fill(0.08),
        track_border: None,
        radius: 6.,
        padding: 0.,
        gap: 0.,
        equal: false,
        height: 24.,
        segment_radius: 6.,
        border: 0.,
        segment_padding: 12.,
        min_width: 30.,
        content_gap: 4.,
        text_size: 13.,
        text_weight: FontWeight::MEDIUM,
        icon_size: 14.,
        off: States {
            rest,
            hover: rest,
            pressed: paint(fill(0.16), text),
            disabled: paint(clear, faded),
        },
        on: States {
            rest: on,
            hover: on,
            pressed: paint(accent.blend(pressed_shade), accent_foreground),
            // The kit fades the segment to 45% and its text to half of that.
            disabled: paint(chosen.opacity(0.45), accent_foreground.opacity(0.5)),
        },
        disabled_opacity: 1.,
        edge: None,
        shadow: Vec::new(),
        plate: None,
        pill: None,
        separator: Some(Separator {
            color: line,
            disabled: line,
            height: 14.,
        }),
        focus: look(Skin::Mac, false, palette).focus,
    }
}

/// `Segmented` of the Windows Community Toolkit. A segment that is on has the face of a
/// standard button and an accent line under its content.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> SegmentedLook {
    let dark = palette.dark;
    let button = look(Skin::Windows, false, palette);
    // The accent in Windows' shade of it.
    let accent = look(Skin::Windows, true, palette);
    let (track, border, hover, pressed) = if dark {
        (
            argb(0x1900_0000),
            argb(0x12ff_ffff),
            argb(0x0fff_ffff),
            argb(0x0aff_ffff),
        )
    } else {
        (
            argb(0x0600_0000),
            argb(0x0f00_0000),
            argb(0x0900_0000),
            argb(0x0600_0000),
        )
    };
    let clear = transparent_black();
    let text = button.rest.foreground;
    let rest = paint(clear, text);
    // The disabled segment keeps its colors, and fades as a whole.
    let chosen = button.rest;
    SegmentedLook {
        track,
        track_disabled: track,
        track_border: Some(border),
        radius: 4.,
        padding: 0.,
        gap: 1.,
        equal: true,
        height: 32.,
        segment_radius: 4.,
        border: 1.,
        segment_padding: 11.,
        min_width: 40.,
        content_gap: 8.,
        text_size: 14.,
        text_weight: FontWeight::NORMAL,
        icon_size: 16.,
        off: States {
            rest,
            hover: paint(hover, text),
            pressed: paint(pressed, button.pressed.foreground),
            disabled: rest,
        },
        on: States {
            rest: chosen,
            hover: chosen,
            pressed: chosen,
            disabled: chosen,
        },
        disabled_opacity: 0.55,
        edge: button.edge,
        shadow: Vec::new(),
        plate: Some(Plate {
            outer: 3.,
            inner: 1.,
        }),
        pill: Some(Pill {
            width: 16.,
            height: 3.,
            bottom: 0.,
            rest: accent.rest.background,
            hover: accent.hover.background,
            pressed: accent.pressed.background,
        }),
        separator: None,
        focus: button.focus,
    }
}

/// `AdwToggleGroup` of libadwaita.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> SegmentedLook {
    let button = look(Skin::Adwaita, false, palette);
    let text = button.rest.foreground;
    let shade = Hsla::from(rgb(0x0000_0006));
    let (chosen, chosen_text) = if palette.dark {
        (white(0.2), gpui::white())
    } else {
        (gpui::white(), shade.opacity(0.8))
    };
    let clear = transparent_black();
    let rest = paint(clear, text);
    // A disabled label or icon keeps 30% of itself.
    let faded = |color: Hsla| color.opacity(0.3);
    let on = paint(chosen, chosen_text);
    let shadow = |y, blur, spread, alpha| BoxShadow {
        color: shade.opacity(alpha),
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    };
    SegmentedLook {
        track: button.rest.background,
        track_disabled: text.opacity(0.05),
        track_border: None,
        radius: 9.,
        padding: 3.,
        // The separator of 1 px and 1 px on each side of it.
        gap: 3.,
        equal: false,
        height: 28.,
        segment_radius: 6.,
        border: 0.,
        segment_padding: 8.,
        min_width: 34.,
        content_gap: 6.,
        text_size: button.metrics.text_size,
        text_weight: FontWeight::BOLD,
        icon_size: 16.,
        off: States {
            rest,
            hover: paint(text.opacity(0.07), text),
            pressed: paint(text.opacity(0.16), text),
            disabled: paint(clear, faded(text)),
        },
        // The color of a segment that is on stays under the pointer.
        on: States {
            rest: on,
            hover: on,
            pressed: on,
            disabled: paint(chosen.opacity(0.5), faded(chosen_text)),
        },
        disabled_opacity: 1.,
        edge: None,
        shadow: vec![shadow(1., 3., 1., 0.07), shadow(2., 6., 2., 0.03)],
        plate: None,
        pill: None,
        separator: Some(Separator {
            color: text.opacity(0.15),
            disabled: text.opacity(0.075),
            height: 22.,
        }),
        focus: FocusRing {
            offset: 0.,
            ..button.focus
        },
    }
}
