//! What a slider looks like in each skin. The values and where they come from are in
//! `reference/slider.md`: change them together.

use gpui::{Hsla, transparent_black};

use crate::Skin;
use crate::glass::GlassKnob;
use crate::look::{
    DISABLED_OPACITY, FocusArea, FocusRing, Palette, Side, argb, black, faded_on_top, look, solid,
    white,
};
use crate::switch::look::ThumbShadow;

/// The colors of a slider in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SliderPaint {
    /// The whole track.
    pub(crate) rail: Hsla,
    /// The part of the track up to the thumb.
    pub(crate) fill: Hsla,
    pub(crate) thumb: Hsla,
    /// A line of 1 px right around the thumb, clear where there is none.
    pub(crate) thumb_ring: Hsla,
    /// The dot in the thumb, where there is one.
    pub(crate) dot: Hsla,
}

/// The colors of a slider in each state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SliderStates {
    pub(crate) rest: SliderPaint,
    pub(crate) hover: SliderPaint,
    pub(crate) pressed: SliderPaint,
    pub(crate) disabled: SliderPaint,
}

/// The diameter of the dot in the thumb in each state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Dot {
    pub(crate) rest: f32,
    /// With the pointer over the thumb.
    pub(crate) hover: f32,
    pub(crate) pressed: f32,
    pub(crate) disabled: f32,
}

/// The border of the thumb, inside its size, with a second line on one side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ThumbBorder {
    pub(crate) color: Hsla,
    pub(crate) edge: (Side, Hsla),
}

/// Everything needed to draw one slider, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SliderLook {
    /// The height of the control, which takes the pointer.
    pub(crate) height: f32,
    /// The height of the track; its ends are half circles.
    pub(crate) track: f32,
    /// From each side of the control to the end of the track.
    pub(crate) track_inset: f32,
    /// From each side of the control to where the center of the thumb stops.
    pub(crate) travel_inset: f32,
    /// The width of the thumb.
    pub(crate) thumb: f32,
    pub(crate) thumb_height: f32,
    pub(crate) thumb_radius: f32,
    pub(crate) thumb_border: Option<ThumbBorder>,
    pub(crate) thumb_shadow: Option<ThumbShadow>,
    /// What the thumb turns into while pressed, around the same center.
    pub(crate) glass: Option<GlassKnob>,
    pub(crate) dot: Option<Dot>,
    pub(crate) states: SliderStates,
    pub(crate) focus: FocusRing,
    /// `Some` puts the ring around the whole control. `None` puts it around the thumb.
    pub(crate) focus_around: Option<FocusArea>,
}

pub(crate) fn slider_look(skin: Skin, palette: Palette) -> SliderLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

/// `paint` as GNOME fades a disabled slider. The thumb lies on the track, so it stays
/// opaque.
fn faded(paint: SliderPaint, background: Hsla) -> SliderPaint {
    SliderPaint {
        rail: paint.rail.opacity(DISABLED_OPACITY),
        fill: paint.fill.opacity(DISABLED_OPACITY),
        thumb: faded_on_top(paint.thumb, background),
        thumb_ring: paint.thumb_ring.opacity(DISABLED_OPACITY),
        dot: paint.dot.opacity(DISABLED_OPACITY),
    }
}

/// The values of Apple's macOS 27 UI kit (`reference/slider.md`).
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> SliderLook {
    let Palette { dark, accent, .. } = palette;
    let (ink, thumb, shade, disabled_fill) = if dark {
        (gpui::white(), solid(0x00de_dede), white(0.08), white(0.03))
    } else {
        (gpui::black(), gpui::white(), black(0.08), black(0.02))
    };
    let paint = |fill: Hsla, thumb_ring: Hsla| SliderPaint {
        rail: ink.opacity(0.1),
        fill,
        thumb,
        thumb_ring,
        dot: transparent_black(),
    };
    let rest = paint(accent, transparent_black());
    SliderLook {
        height: 24.,
        track: 6.,
        // The thumb's center stops 2 px inside each end of the track.
        track_inset: 8.,
        travel_inset: 10.,
        thumb: 20.,
        thumb_height: 16.,
        thumb_radius: 8.,
        thumb_border: None,
        thumb_shadow: Some(ThumbShadow {
            color: black(0.12),
            offset_y: 0.5,
            blur: 6.,
        }),
        glass: Some(GlassKnob::new(dark, 25., 20.)),
        dot: None,
        states: SliderStates {
            rest,
            hover: rest,
            pressed: paint(accent.blend(shade), transparent_black()),
            // A disabled thumb has no shadow here: a line keeps it apart from the window.
            disabled: paint(disabled_fill, black(0.1)),
        },
        focus: look(Skin::Mac, false, palette).focus,
        focus_around: None,
    }
}

#[cfg(feature = "windows")]
fn windows(palette: Palette) -> SliderLook {
    let button = look(Skin::Windows, false, palette);
    // The fill and the dot take the colors of an accent button.
    let accent = look(Skin::Windows, true, palette);
    let (rail, rail_disabled, thumb) = if palette.dark {
        (argb(0x8bff_ffff), argb(0x3fff_ffff), solid(0x0045_4545))
    } else {
        (argb(0x7200_0000), argb(0x5100_0000), gpui::white())
    };
    let paint = |rail: Hsla, color: Hsla| SliderPaint {
        rail,
        fill: color,
        thumb,
        thumb_ring: transparent_black(),
        dot: color,
    };
    SliderLook {
        height: 32.,
        track: 4.,
        track_inset: 0.,
        // Half of the thumb of the template, 18 px, which draws 2 px past itself.
        travel_inset: 9.,
        thumb: 22.,
        thumb_height: 22.,
        // `SliderThumbCornerRadius`.
        thumb_radius: 10.,
        thumb_border: button.edge.map(|edge| ThumbBorder {
            color: button.rest.border,
            edge,
        }),
        thumb_shadow: None,
        glass: None,
        // The template's dot of 12 px, at the scale each of its states gives it.
        dot: Some(Dot {
            rest: 12. * 0.86,
            hover: 12. * 1.167,
            pressed: 12. * 0.71,
            disabled: 12. * 1.167,
        }),
        states: SliderStates {
            rest: paint(rail, accent.rest.background),
            hover: paint(rail, accent.hover.background),
            pressed: paint(rail, accent.pressed.background),
            disabled: paint(rail_disabled, accent.disabled.background),
        },
        focus: button.focus,
        // `FocusVisualMargin` -7,0.
        focus_around: Some(FocusArea {
            x: 7.,
            y: 0.,
            // `ControlCornerRadius`.
            radius: 4.,
        }),
    }
}

#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> SliderLook {
    let Palette {
        dark,
        accent,
        accent_foreground,
        background,
    } = palette;
    // The window's text color, which the track is a share of.
    let (text, slider) = if dark {
        (gpui::white(), solid(0x00d2_d2d2))
    } else {
        (argb(0xcc00_0006), gpui::white())
    };
    let paint = |share: f32, fill: Hsla, thumb: Hsla| SliderPaint {
        rail: text.opacity(share),
        fill,
        thumb,
        thumb_ring: argb(0x1a00_0006),
        dot: transparent_black(),
    };
    let rest = paint(0.15, accent, slider);
    // libadwaita draws a pressed slider as one under the pointer.
    let hover = paint(
        0.2,
        accent.blend(accent_foreground.opacity(0.1)),
        gpui::white(),
    );
    SliderLook {
        // The trough of 4 px with 12 px around it.
        height: 28.,
        track: 4.,
        track_inset: 12.,
        travel_inset: 14.,
        thumb: 20.,
        thumb_height: 20.,
        thumb_radius: 10.,
        thumb_border: None,
        thumb_shadow: Some(ThumbShadow {
            color: argb(0x3300_0006),
            offset_y: 2.,
            blur: 4.,
        }),
        glass: None,
        dot: None,
        states: SliderStates {
            rest,
            hover,
            pressed: hover,
            disabled: faded(rest, background),
        },
        focus: FocusRing {
            color: accent.opacity(0.5),
            width: 2.,
            offset: 0.,
            inner: None,
        },
        focus_around: None,
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::slider_look;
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
    fn each_skin_has_its_own_sizes() {
        let sizes = SKINS.map(|skin| {
            let look = slider_look(skin, palette(false));
            let thumb = (look.thumb, look.thumb_height);
            (look.height, thumb, look.travel_inset, look.track_inset)
        });
        assert_eq!(
            sizes,
            [
                (24., (20., 16.), 10., 8.),
                (32., (22., 22.), 9., 0.),
                (28., (20., 20.), 14., 12.)
            ]
        );
    }

    #[test]
    fn only_the_mac_turns_its_thumb_into_glass() {
        let glasses = SKINS.map(|skin| {
            slider_look(skin, palette(false))
                .glass
                .map(|glass| (glass.width, glass.height))
        });
        assert_eq!(glasses, [Some((25., 20.)), None, None]);
    }

    #[test]
    fn the_thumb_stays_in_the_height_and_the_dot_in_the_thumb() {
        for skin in SKINS {
            let look = slider_look(skin, palette(false));
            assert!(look.thumb_height <= look.height, "{skin:?}");
            assert!(look.track < look.thumb_height, "{skin:?}");
            assert!(look.travel_inset >= look.track_inset, "{skin:?}");
            if let Some(dot) = look.dot {
                for size in [dot.rest, dot.hover, dot.pressed, dot.disabled] {
                    assert!(size < look.thumb, "{skin:?} {size}");
                }
            }
        }
    }

    #[test]
    fn disabled_differs_from_enabled_and_the_fill_from_the_rail() {
        for skin in SKINS {
            for dark in [false, true] {
                let states = slider_look(skin, palette(dark)).states;
                assert_ne!(states.disabled, states.rest, "{skin:?} {dark}");
                assert_ne!(states.rest.fill, states.rest.rail, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn a_disabled_thumb_hides_the_track() {
        for skin in SKINS {
            for dark in [false, true] {
                let thumb = slider_look(skin, palette(dark)).states.disabled.thumb;
                assert!((thumb.a - 1.).abs() < f32::EPSILON, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn only_windows_has_a_dot_and_rings_the_whole_control() {
        for skin in SKINS {
            let look = slider_look(skin, palette(false));
            let windows = skin == Skin::Windows;
            assert_eq!(look.dot.is_some(), windows, "{skin:?}");
            assert_eq!(look.thumb_border.is_some(), windows, "{skin:?}");
            assert_eq!(look.focus_around.is_some(), windows, "{skin:?}");
        }
    }
}
