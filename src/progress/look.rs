//! What a progress bar looks like in each skin, and how it moves while the amount of work
//! is unknown. The values and where they come from are in `reference/progress.md`: change
//! them together.

use std::time::Duration;

use gpui::Hsla;
use gpui::base::Easing;

use crate::Skin;
use crate::look::{Palette, argb, black, look, white};

/// How the bars of a progress bar move while the amount of work is unknown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Motion {
    /// macOS: one bar that fades towards its back crosses from the start to the end, again
    /// and again.
    Sweep,
    /// Windows: a shorter and then a longer bar cross, each in its own time.
    TwoBars,
    /// GNOME: one bar goes to the end and back.
    Bounce,
}

impl Motion {
    /// How long one round takes.
    pub(crate) fn period(self) -> Duration {
        Duration::from_secs(match self {
            Self::Sweep => 1,
            Self::TwoBars | Self::Bounce => 2,
        })
    }

    /// The width of each bar, as a share of the control's.
    pub(crate) fn widths(self) -> &'static [f32] {
        match self {
            Self::Sweep => &[0.6],
            Self::TwoBars => &[0.4, 0.6],
            Self::Bounce => &[0.2],
        }
    }

    /// Whether a bar fades towards its back, as that of macOS does.
    pub(crate) fn fades(self) -> bool {
        self == Self::Sweep
    }

    /// Whether a bar past an end of the control is cut off there, with a flat end, as the
    /// Windows template clips. Else only the part inside is drawn, with its round ends.
    pub(crate) fn clips(self) -> bool {
        self == Self::TwoBars
    }

    /// Where bar number `bar`, `width` wide, is drawn at `time`: its start and its width,
    /// as [`Motion::place`] takes them.
    pub(crate) fn drawn(self, bar: usize, width: f32, time: f32) -> (f32, f32) {
        let start = self.place(bar, width, time);
        if self.clips() {
            return (start, width);
        }
        let inside = start.clamp(0., 1.);
        (inside, (start + width).clamp(0., 1.) - inside)
    }

    /// Where bar number `bar`, `width` wide, starts when `time` of a round has passed, both
    /// from 0 to 1. The place is a share of the control's width from its start: below 0 and
    /// past `1 - width` the bar is partly or wholly outside.
    pub(crate) fn place(self, bar: usize, width: f32, time: f32) -> f32 {
        match self {
            Self::Sweep => between(-width, 1., time),
            Self::Bounce => {
                // 0 to 1 in the first half of the round, back in the second.
                let there = 1. - (2. * time - 1.).abs();
                between(0., 1. - width, there)
            }
            // The key frames of the template, in shares of its 2 s.
            Self::TwoBars if bar == 0 => between(-width, 3. * width, spline(time / 0.75)),
            Self::TwoBars => between(-1.5 * width, 1.66 * width, spline((time - 0.375) / 0.625)),
        }
    }
}

fn between(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

/// The `KeySpline` 0.4,0.0 0.6,1.0 of the Windows template at `time`, held at its ends.
fn spline(time: f32) -> f32 {
    let time = time.clamp(0., 1.);
    // The points are in range, so the curve is always there.
    Easing::cubic_bezier(0.4, 0., 0.6, 1.).map_or(time, |curve| curve.sample(time))
}

/// Everything needed to draw one progress bar, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ProgressLook {
    /// The height of the control and of the filled part.
    pub(crate) height: f32,
    /// The radius of the filled part.
    pub(crate) radius: f32,
    /// The height of the track, in the middle of the control.
    pub(crate) track: f32,
    pub(crate) track_radius: f32,
    pub(crate) rail: Hsla,
    /// A line of half a pixel inside the track's edge, where there is one.
    pub(crate) rail_border: Option<Hsla>,
    pub(crate) fill: Hsla,
    pub(crate) motion: Motion,
    /// Whether the track goes while the amount of work is unknown.
    pub(crate) bare: bool,
}

pub(crate) fn progress_look(skin: Skin, palette: Palette) -> ProgressLook {
    let Palette { dark, accent, .. } = palette;
    match skin {
        // Apple's macOS 27 UI kit; how the bar moves is an estimate.
        #[cfg(feature = "macos")]
        Skin::Mac => ProgressLook {
            height: 10.,
            radius: 5.,
            track: 10.,
            track_radius: 5.,
            rail: if dark { white(0.08) } else { black(0.06) },
            rail_border: Some(if dark { white(0.04) } else { black(0.07) }),
            fill: accent,
            motion: Motion::Sweep,
            bare: false,
        },
        #[cfg(feature = "windows")]
        Skin::Windows => ProgressLook {
            // `ProgressBarMinHeight`, `ProgressBarCornerRadius`.
            height: 3.,
            radius: 1.5,
            // `ProgressBarTrackHeight`, `ProgressBarTrackCornerRadius`.
            track: 1.,
            track_radius: 0.5,
            // `ControlStrongStrokeColorDefault`.
            rail: if dark {
                argb(0x8bff_ffff)
            } else {
                argb(0x7200_0000)
            },
            rail_border: None,
            // The accent fill, as an accent button has it.
            fill: look(Skin::Windows, true, palette).rest.background,
            motion: Motion::TwoBars,
            bare: true,
        },
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => ProgressLook {
            height: 8.,
            radius: 4.,
            track: 8.,
            track_radius: 4.,
            // The trough of a scale: a share of the window's text color.
            rail: if dark {
                white(0.15)
            } else {
                argb(0xcc00_0006).opacity(0.15)
            },
            rail_border: None,
            fill: accent,
            motion: Motion::Bounce,
            bare: false,
        },
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::{Motion, progress_look};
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

    fn assert_place(motion: Motion, bar: usize, time: f32, expected: f32) {
        let width = motion.widths().get(bar).copied().unwrap();
        let place = motion.place(bar, width, time);
        assert!(
            (place - expected).abs() < 0.01,
            "{motion:?} bar {bar} at {time}: {place}, not {expected}"
        );
    }

    #[test]
    fn each_skin_has_its_own_heights() {
        let heights = SKINS.map(|skin| {
            let look = progress_look(skin, palette(false));
            (look.height, look.track)
        });
        assert_eq!(heights, [(10., 10.), (3., 1.), (8., 8.)]);
    }

    #[test]
    fn the_fill_differs_from_the_rail_and_only_windows_drops_it() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = progress_look(skin, palette(dark));
                assert_ne!(look.fill, look.rail, "{skin:?} {dark}");
                assert_eq!(look.bare, skin == Skin::Windows, "{skin:?}");
            }
        }
    }

    #[test]
    fn only_the_mac_has_a_line_around_its_rail() {
        for dark in [false, true] {
            let lines = SKINS.map(|skin| progress_look(skin, palette(dark)).rail_border);
            assert_eq!(lines.map(|line| line.is_some()), [true, false, false]);
        }
    }

    #[test]
    fn one_bar_sweeps_in_and_out() {
        assert_place(Motion::Sweep, 0, 0., -0.6);
        assert_place(Motion::Sweep, 0, 1., 1.);
    }

    #[test]
    fn only_windows_draws_a_bar_past_the_ends() {
        let assert_drawn = |motion: Motion, time: f32, expected: (f32, f32)| {
            let width = motion.widths().first().copied().unwrap();
            let (start, width) = motion.drawn(0, width, time);
            assert!(
                (start - expected.0).abs() < 0.01 && (width - expected.1).abs() < 0.01,
                "{motion:?} at {time}: ({start}, {width}), not {expected:?}"
            );
        };
        // Not yet in, half in, all in, half out, gone.
        assert_drawn(Motion::Sweep, 0., (0., 0.));
        assert_drawn(Motion::Sweep, 0.125, (0., 0.2));
        assert_drawn(Motion::Sweep, 0.5, (0.2, 0.6));
        assert_drawn(Motion::Sweep, 0.875, (0.8, 0.2));
        assert_drawn(Motion::Sweep, 1., (1., 0.));
        assert_drawn(Motion::Bounce, 0.25, (0.4, 0.2));
        assert_drawn(Motion::TwoBars, 0., (-0.4, 0.4));
    }

    #[test]
    fn one_bar_goes_to_the_end_and_back() {
        assert_place(Motion::Bounce, 0, 0., 0.);
        assert_place(Motion::Bounce, 0, 0.25, 0.4);
        assert_place(Motion::Bounce, 0, 0.5, 0.8);
        assert_place(Motion::Bounce, 0, 0.75, 0.4);
        assert_place(Motion::Bounce, 0, 1., 0.);
    }

    #[test]
    fn the_windows_bars_keep_the_times_of_the_template() {
        // The short one: from -40% to 120% in the first 1.5 s of 2, then it waits.
        assert_place(Motion::TwoBars, 0, 0., -0.4);
        assert_place(Motion::TwoBars, 0, 0.375, 0.4);
        assert_place(Motion::TwoBars, 0, 0.75, 1.2);
        assert_place(Motion::TwoBars, 0, 1., 1.2);
        // The long one waits 0.75 s, then crosses.
        assert_place(Motion::TwoBars, 1, 0., -0.9);
        assert_place(Motion::TwoBars, 1, 0.375, -0.9);
        assert_place(Motion::TwoBars, 1, 1., 0.996);
    }
}
