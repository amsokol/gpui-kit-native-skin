//! What a switch looks like in each skin. The values and where they come from are in
//! `reference/switch.md`: change them together.

use gpui::{FontWeight, Hsla, transparent_black};

use crate::Skin;
use crate::glass::GlassKnob;
use crate::look::{
    DISABLED_OPACITY, FocusArea, FocusRing, Palette, argb, black, faded_on_top, look, solid, white,
};

/// The colors of a switch in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SwitchPaint {
    pub(crate) track: Hsla,
    /// The border of the track, where it has one.
    pub(crate) border: Hsla,
    pub(crate) thumb: Hsla,
}

/// The colors of a switch that is on or off.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SwitchStates {
    pub(crate) rest: SwitchPaint,
    pub(crate) hover: SwitchPaint,
    pub(crate) pressed: SwitchPaint,
    pub(crate) disabled: SwitchPaint,
}

/// The width and height of the thumb.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Thumb {
    pub(crate) width: f32,
    pub(crate) height: f32,
}

/// The soft shadow under the thumb of an enabled switch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ThumbShadow {
    pub(crate) color: Hsla,
    pub(crate) offset_y: f32,
    pub(crate) blur: f32,
}

/// Everything needed to draw one switch, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SwitchLook {
    pub(crate) width: f32,
    /// The height of the track; its ends are half circles.
    pub(crate) height: f32,
    /// The width of the track's border.
    pub(crate) border: f32,
    pub(crate) thumb: Thumb,
    pub(crate) thumb_hover: Thumb,
    pub(crate) thumb_pressed: Thumb,
    pub(crate) off: SwitchStates,
    pub(crate) on: SwitchStates,
    pub(crate) thumb_shadow: Option<ThumbShadow>,
    /// What the thumb turns into while pressed, in place of `thumb_pressed`.
    pub(crate) glass: Option<GlassKnob>,
    /// Between the track and the label.
    pub(crate) gap: f32,
    pub(crate) text_size: f32,
    pub(crate) text_weight: FontWeight,
    pub(crate) text: Hsla,
    pub(crate) text_disabled: Hsla,
    pub(crate) focus: FocusRing,
    /// `Some` puts the ring around the whole control, label included. `None` puts it
    /// around the track.
    pub(crate) focus_around: Option<FocusArea>,
}

impl SwitchLook {
    /// From the left edge of the track to the left edge of a thumb that has travelled
    /// `position` of its way, 0 off and 1 on. A thumb keeps the same distance from the
    /// track's end as from its top.
    pub(crate) fn thumb_left(&self, thumb: Thumb, position: f32) -> f32 {
        let inset = (self.height - thumb.height) / 2.;
        inset + position * (self.width - 2. * inset - thumb.width)
    }

    /// The same for the glass, which stands around the center of the thumb at rest and is
    /// larger than the track is high.
    pub(crate) fn glass_left(&self, glass: GlassKnob, position: f32) -> f32 {
        self.thumb_left(self.thumb, position) + (self.thumb.width - glass.width) / 2.
    }
}

pub(crate) fn switch_look(skin: Skin, palette: Palette) -> SwitchLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

fn paint(track: Hsla, border: Hsla, thumb: Hsla) -> SwitchPaint {
    SwitchPaint {
        track,
        border,
        thumb,
    }
}

/// `paint` as macOS and GNOME fade a disabled switch.
fn faded(paint: SwitchPaint, background: Hsla) -> SwitchPaint {
    SwitchPaint {
        track: paint.track.opacity(DISABLED_OPACITY),
        border: paint.border.opacity(DISABLED_OPACITY),
        thumb: faded_on_top(paint.thumb, background),
    }
}

fn round(size: f32) -> Thumb {
    Thumb {
        width: size,
        height: size,
    }
}

/// The values of Apple's macOS 27 UI kit; the disabled switch and the label's gap are
/// estimates (`reference/switch.md`).
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> SwitchLook {
    let Palette {
        dark,
        accent,
        background,
        ..
    } = palette;
    let (ink, thumb, text, shade) = if dark {
        (gpui::white(), white(0.85), gpui::white(), white(0.08))
    } else {
        (
            gpui::black(),
            gpui::white(),
            solid(0x0036_3636),
            black(0.08),
        )
    };
    let states = |rest: Hsla, pressed: Hsla| {
        let rest = paint(rest, transparent_black(), thumb);
        SwitchStates {
            rest,
            hover: rest,
            pressed: paint(pressed, rest.border, thumb),
            disabled: faded(rest, background),
        }
    };
    let capsule = Thumb {
        width: 32.,
        height: 20.,
    };
    SwitchLook {
        width: 54.,
        height: 24.,
        border: 0.,
        thumb: capsule,
        thumb_hover: capsule,
        thumb_pressed: capsule,
        off: states(ink.opacity(0.1), ink.opacity(0.19)),
        on: states(accent, accent.blend(shade)),
        thumb_shadow: Some(ThumbShadow {
            color: black(0.05),
            offset_y: 3.,
            blur: 36.,
        }),
        glass: Some(GlassKnob::new(dark, 50., 31.)),
        gap: 8.,
        text_size: 13.,
        text_weight: FontWeight::MEDIUM,
        text,
        text_disabled: text.opacity(DISABLED_OPACITY),
        focus: look(Skin::Mac, false, palette).focus,
        focus_around: None,
    }
}

#[cfg(feature = "windows")]
fn windows(palette: Palette) -> SwitchLook {
    let button = look(Skin::Windows, false, palette);
    // The switch that is on takes the colors of an accent button.
    let accent = look(Skin::Windows, true, palette);
    let clear = transparent_black();
    let colors = if palette.dark {
        [
            0x1900_0000,
            0x0bff_ffff,
            0x12ff_ffff,
            0x8bff_ffff,
            0x28ff_ffff,
            0xc5ff_ffff,
            0x5dff_ffff,
        ]
    } else {
        [
            0x0600_0000,
            0x0f00_0000,
            0x1800_0000,
            0x7200_0000,
            0x3700_0000,
            0x9e00_0000,
            0x5c00_0000,
        ]
    };
    let [
        fill,
        fill_hover,
        fill_pressed,
        stroke,
        stroke_disabled,
        knob,
        knob_disabled,
    ] = colors.map(argb);
    let off = SwitchStates {
        rest: paint(fill, stroke, knob),
        hover: paint(fill_hover, stroke, knob),
        pressed: paint(fill_pressed, stroke, knob),
        disabled: paint(clear, stroke_disabled, knob_disabled),
    };
    // On, the track has no border.
    let filled = |track: Hsla, thumb: Hsla| paint(track, clear, thumb);
    let on = SwitchStates {
        rest: filled(accent.rest.background, accent.rest.foreground),
        hover: filled(accent.hover.background, accent.rest.foreground),
        pressed: filled(accent.pressed.background, accent.rest.foreground),
        disabled: filled(accent.disabled.background, accent.disabled.foreground),
    };
    SwitchLook {
        width: 40.,
        height: 20.,
        border: 1.,
        thumb: round(12.),
        thumb_hover: round(14.),
        thumb_pressed: Thumb {
            width: 17.,
            height: 14.,
        },
        off,
        on,
        thumb_shadow: None,
        glass: None,
        gap: 12.,
        text_size: 14.,
        text_weight: FontWeight::NORMAL,
        text: button.rest.foreground,
        text_disabled: button.disabled.foreground,
        focus: button.focus,
        // `FocusVisualMargin` -7,-3, around an area 5 px higher than the track on each side.
        focus_around: Some(FocusArea {
            x: 7.,
            y: 8.,
            // `ControlCornerRadius`.
            radius: 4.,
        }),
    }
}

#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> SwitchLook {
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
    let clear = transparent_black();
    let white = gpui::white();
    let trough = |share, thumb| paint(text.opacity(share), clear, thumb);
    let off = SwitchStates {
        rest: trough(0.15, slider),
        hover: trough(0.2, white),
        pressed: trough(0.25, white),
        disabled: faded(trough(0.15, slider), background),
    };
    let filled = |track| paint(track, clear, white);
    let on = SwitchStates {
        rest: filled(accent),
        hover: filled(accent.blend(accent_foreground.opacity(0.1))),
        pressed: filled(accent.blend(argb(0x3300_0006))),
        disabled: faded(filled(accent), background),
    };
    SwitchLook {
        width: 46.,
        height: 26.,
        border: 0.,
        thumb: round(20.),
        thumb_hover: round(20.),
        thumb_pressed: round(20.),
        off,
        on,
        thumb_shadow: Some(ThumbShadow {
            color: argb(0x3300_0006),
            offset_y: 2.,
            blur: 4.,
        }),
        glass: None,
        gap: 12.,
        // 11 pt, GNOME's default.
        text_size: 14.67,
        text_weight: FontWeight::NORMAL,
        text,
        text_disabled: text.opacity(DISABLED_OPACITY),
        focus: FocusRing {
            color: accent.opacity(0.5),
            width: 2.,
            offset: 1.,
            inner: None,
        },
        focus_around: None,
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::switch_look;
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
    fn each_skin_has_its_own_track() {
        let tracks = SKINS.map(|skin| {
            let look = switch_look(skin, palette(false));
            (look.width, look.height, look.thumb.width)
        });
        assert_eq!(tracks, [(54., 24., 32.), (40., 20., 12.), (46., 26., 20.)]);
    }

    #[test]
    fn on_differs_from_off_and_disabled_from_enabled() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = switch_look(skin, palette(dark));
                assert_ne!(look.on.rest, look.off.rest, "{skin:?} {dark}");
                for states in [look.off, look.on] {
                    assert_ne!(states.disabled, states.rest, "{skin:?} {dark}");
                    assert_ne!(states.pressed, states.rest, "{skin:?} {dark}");
                }
            }
        }
    }

    #[test]
    fn the_glass_of_the_mac_stands_around_the_center_of_the_thumb() {
        let glasses = SKINS.map(|skin| switch_look(skin, palette(false)).glass.is_some());
        assert_eq!(glasses, [true, false, false]);
        let look = switch_look(Skin::Mac, palette(false));
        let glass = look.glass.unwrap();
        assert_eq!((glass.width, glass.height), (50., 31.));
        // As in the kit, off and on.
        assert!((look.glass_left(glass, 0.) + 7.).abs() < f32::EPSILON);
        assert!((look.glass_left(glass, 1.) - 11.).abs() < f32::EPSILON);
    }

    #[test]
    fn a_disabled_thumb_hides_the_track() {
        for skin in [Skin::Mac, Skin::Adwaita] {
            for dark in [false, true] {
                let on = switch_look(skin, palette(dark)).on.disabled;
                assert!((on.thumb.a - 1.).abs() < f32::EPSILON, "{skin:?} {dark}");
                assert_ne!(on.thumb, on.track, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn the_thumb_stays_inside_the_track_and_ends_where_it_mirrors_its_start() {
        for skin in SKINS {
            let look = switch_look(skin, palette(false));
            for thumb in [look.thumb, look.thumb_hover, look.thumb_pressed] {
                let off = look.thumb_left(thumb, 0.);
                let on = look.thumb_left(thumb, 1.);
                assert!(off > 0. && on > off, "{skin:?} {thumb:?}");
                let end = look.width - on - thumb.width;
                assert!((end - off).abs() < 0.001, "{skin:?} {thumb:?}");
            }
        }
    }

    #[test]
    fn only_windows_changes_the_thumbs_size_and_rings_the_label_too() {
        for skin in SKINS {
            let look = switch_look(skin, palette(false));
            let windows = skin == Skin::Windows;
            assert_eq!(look.thumb != look.thumb_hover, windows, "{skin:?}");
            assert_eq!(look.thumb != look.thumb_pressed, windows, "{skin:?}");
            assert_eq!(look.focus_around.is_some(), windows, "{skin:?}");
        }
    }
}
