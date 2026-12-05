//! What a spinner looks like in each skin, and how it moves. The values and where they come
//! from are in `reference/spinner.md`: change them together.
//!
//! Angles are in radians, 0 at 3 o'clock and growing clockwise, as on a screen, where y
//! grows downwards.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::time::Duration;

use gpui::Hsla;

use crate::Skin;
#[cfg(feature = "windows")]
use crate::look::look;
use crate::look::{Palette, argb, black, white};

/// How many spokes the spinner of macOS has.
pub(crate) const SPOKES: u16 = 8;

/// The spinner of GNOME, from `adw-spinner-paintable.c`.
mod adw {
    use std::f32::consts::PI;

    /// One turn of the angle the arc is built on.
    pub(super) const TURN_MS: u64 = 1200;
    /// After this many turns the motion repeats.
    pub(super) const TURNS: u16 = 53;
    pub(super) const START_ANGLE: f32 = PI * 0.35;
    pub(super) const MIN_ARC: f32 = PI * 0.015;
    pub(super) const MAX_ARC: f32 = PI * 0.9;
    pub(super) const IDLE: f32 = PI * 0.9;
    pub(super) const OVERLAP: f32 = PI * 0.7;
    pub(super) const EXTEND: f32 = PI * 1.1;
    pub(super) const CONTRACT: f32 = PI * 1.35;
    /// The part of the angle after which the arc does the same again.
    pub(super) const CYCLE: f32 = IDLE + EXTEND + CONTRACT - OVERLAP;
    /// The largest radius that is drawn, in pixels.
    pub(super) const MAX_RADIUS: f32 = 32.;
    pub(super) const TRACK_OPACITY: f32 = 0.15;
}

/// What a spinner shows at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Pose {
    /// Spokes, of which this one is the brightest, counted clockwise from 12 o'clock.
    Spokes { head: u16 },
    /// An arc from `from`, `sweep` long clockwise.
    Arc { from: f32, sweep: f32 },
}

/// Where in the box of a spinner its strokes lie, in pixels from the center.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Reach {
    /// Where a spoke starts. Not used by an arc.
    pub(crate) inner: f32,
    /// Where a spoke ends, or the radius of an arc.
    pub(crate) outer: f32,
    /// The width of a stroke, whose ends are round.
    pub(crate) width: f32,
}

/// How a spinner moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Motion {
    /// macOS: the brightest of the spokes goes round, a spoke at a time.
    Spokes,
    /// Windows: an arc grows to half of the circle and shrinks, while it turns.
    GrowingArc,
    /// GNOME: an arc whose two ends take turns to run ahead.
    ChasingArc,
}

impl Motion {
    /// How long it takes until the motion repeats.
    pub(crate) fn period(self) -> Duration {
        match self {
            Self::Spokes => Duration::from_secs(1),
            Self::GrowingArc => Duration::from_secs(2),
            Self::ChasingArc => Duration::from_millis(adw::TURN_MS * u64::from(adw::TURNS)),
        }
    }

    /// What is shown when `time` of a period has passed, from 0 to 1.
    pub(crate) fn pose(self, time: f32) -> Pose {
        match self {
            Self::Spokes => {
                let head = (0..SPOKES)
                    .rev()
                    .find(|spoke| time * f32::from(SPOKES) >= f32::from(*spoke))
                    .unwrap_or(0);
                Pose::Spokes {
                    head: if time >= 1. { 0 } else { head },
                }
            }
            // Two and a half turns in a round. In the first half the front of the arc
            // runs ahead by half a turn, in the second its back catches up.
            Self::GrowingArc => {
                let turned = 2.5 * TAU * time;
                if time < 0.5 {
                    Pose::Arc {
                        from: turned,
                        sweep: TAU * time,
                    }
                } else {
                    Pose::Arc {
                        from: turned + TAU * (time - 0.5),
                        sweep: TAU * (1. - time),
                    }
                }
            }
            Self::ChasingArc => chasing(time * TAU * f32::from(adw::TURNS)),
        }
    }

    /// What is shown where the application asks for reduced motion.
    pub(crate) fn still(self) -> Pose {
        match self {
            Self::Spokes => self.pose(0.),
            // The longest the arc gets: the library's choice.
            Self::GrowingArc => self.pose(0.5),
            // As libadwaita draws it without an animation.
            Self::ChasingArc => chasing(adw::EXTEND - adw::OVERLAP / 2.),
        }
    }

    /// Where the strokes lie in a box `side` pixels wide and high.
    pub(crate) fn reach(self, side: f32) -> Reach {
        match self {
            // Capsules of 4 by 10 px in a box of 32, their ends included.
            Self::Spokes => Reach {
                inner: side * 8. / 32.,
                outer: side * 14. / 32.,
                width: side * 4. / 32.,
            },
            // A circle of radius 7 and a line of 1.5, both 5 times, in a box of 80.
            Self::GrowingArc => Reach {
                inner: side * 35. / 80.,
                outer: side * 35. / 80.,
                width: side * 7.5 / 80.,
            },
            Self::ChasingArc => {
                let radius = (side / 2.).floor().min(adw::MAX_RADIUS);
                let width = radius / 4.;
                Reach {
                    inner: radius - width / 2.,
                    outer: radius - width / 2.,
                    width,
                }
            }
        }
    }
}

/// `adw_spinner_paintable_snapshot_with_weight` at the angle `base`.
fn chasing(base: f32) -> Pose {
    let angle = base % adw::CYCLE;
    // `get_arc_start`: the front of the arc.
    let extended = ease_in_out_sine((angle / adw::EXTEND).min(1.));
    // `get_arc_end`: its back.
    let contracted = if angle < adw::EXTEND - adw::OVERLAP {
        0.
    } else if angle > adw::CYCLE - adw::IDLE {
        1.
    } else {
        ease_in_out_sine((angle - adw::EXTEND + adw::OVERLAP) / adw::CONTRACT)
    };
    let length = adw::MAX_ARC - adw::MIN_ARC;
    let drift = angle * adw::MAX_ARC / adw::CYCLE;
    let front = adw::MIN_ARC + length * extended - drift;
    let back = length * contracted - drift;
    Pose::Arc {
        from: (base + back + adw::START_ANGLE).rem_euclid(TAU),
        sweep: front - back,
    }
}

fn ease_in_out_sine(time: f32) -> f32 {
    -0.5 * ((PI * time).cos() - 1.)
}

/// The direction of a spoke, counted clockwise from 12 o'clock.
pub(crate) fn spoke_angle(spoke: u16) -> f32 {
    TAU * f32::from(spoke) / f32::from(SPOKES) - FRAC_PI_2
}

/// How much of the color a spoke has while `head` is the brightest one: 55% for the head,
/// 7% less for each spoke behind it.
pub(crate) fn spoke_opacity(spoke: u16, head: u16) -> f32 {
    let behind = (head + SPOKES - spoke) % SPOKES;
    0.55 - 0.07 * f32::from(behind)
}

/// Everything needed to draw one spinner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SpinnerLook {
    /// The width and height it takes of itself, in pixels.
    pub(crate) size: f32,
    /// The least width and height, in pixels.
    pub(crate) min: f32,
    pub(crate) color: Hsla,
    /// The circle under the arc.
    pub(crate) track: Option<Hsla>,
    pub(crate) motion: Motion,
}

/// The look of a spinner in `skin`, with `color` in place of the skin's own.
pub(crate) fn spinner_look(skin: Skin, palette: Palette, color: Option<Hsla>) -> SpinnerLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette, color),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette, color),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette, color),
    }
}

/// Apple's macOS 27 UI kit; how fast it turns is an estimate.
#[cfg(feature = "macos")]
fn mac(palette: Palette, color: Option<Hsla>) -> SpinnerLook {
    SpinnerLook {
        size: 32.,
        min: 0.,
        // The opacity of each spoke goes on top.
        color: color.unwrap_or_else(|| if palette.dark { white(1.) } else { black(1.) }),
        track: None,
        motion: Motion::Spokes,
    }
}

#[cfg(feature = "windows")]
fn windows(palette: Palette, color: Option<Hsla>) -> SpinnerLook {
    SpinnerLook {
        // `Width`, `Height`, `MinWidth` and `MinHeight` of the style.
        size: 32.,
        min: 16.,
        // The accent fill, as an accent button has it.
        color: color.unwrap_or_else(|| look(Skin::Windows, true, palette).rest.background),
        track: None,
        motion: Motion::GrowingArc,
    }
}

#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette, color: Option<Hsla>) -> SpinnerLook {
    // The color of the window's text.
    let color = color.unwrap_or_else(|| {
        if palette.dark {
            white(1.)
        } else {
            argb(0xcc00_0006)
        }
    });
    SpinnerLook {
        // `MIN_SIZE`, which is also the natural size.
        size: 16.,
        min: 16.,
        color,
        track: Some(color.opacity(adw::TRACK_OPACITY)),
        motion: Motion::ChasingArc,
    }
}

#[cfg(test)]
mod tests {
    use std::f32::consts::{PI, TAU};

    use gpui::rgb;

    use super::{Motion, Pose, SPOKES, adw, spinner_look, spoke_angle, spoke_opacity};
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

    fn arc(pose: Pose) -> (f32, f32) {
        match pose {
            Pose::Arc { from, sweep } => Some((from, sweep)),
            Pose::Spokes { .. } => None,
        }
        .unwrap()
    }

    /// Whether two angles point the same way.
    fn same(angle: f32, other: f32) -> bool {
        let apart = (angle - other).rem_euclid(TAU);
        apart.min(TAU - apart) < 0.001
    }

    #[test]
    fn each_skin_has_its_own_sizes_and_motion() {
        let found = SKINS.map(|skin| {
            let look = spinner_look(skin, palette(false), None);
            (look.size, look.min, look.motion, look.track.is_some())
        });
        assert_eq!(
            found,
            [
                (32., 0., Motion::Spokes, false),
                (32., 16., Motion::GrowingArc, false),
                (16., 16., Motion::ChasingArc, true),
            ]
        );
    }

    #[test]
    fn a_color_of_its_own_takes_the_place_of_the_skins() {
        let red = rgb(0x00ff_0000).into();
        for skin in SKINS {
            for dark in [false, true] {
                assert_ne!(spinner_look(skin, palette(dark), None).color, red);
                let look = spinner_look(skin, palette(dark), Some(red));
                assert_eq!(look.color, red, "{skin:?}");
                if skin == Skin::Adwaita {
                    assert_eq!(look.track, Some(red.opacity(0.15)));
                }
            }
        }
    }

    #[test]
    fn the_windows_arc_grows_to_half_of_the_circle_and_back() {
        // The time, where the arc starts and how long it is, in turns.
        for (time, from, sweep) in [
            (0., 0., 0.),
            (0.25, 0.625, 0.25),
            (0.5, 1.25, 0.5),
            (0.75, 2.125, 0.25),
            (1., 3., 0.),
        ] {
            let found = arc(Motion::GrowingArc.pose(time));
            assert!(same(found.0, from * TAU), "{time}: {found:?}");
            assert!((found.1 - sweep * TAU).abs() < 0.001, "{time}: {found:?}");
        }
    }

    #[test]
    fn the_gnome_arc_stays_within_its_lengths() {
        for step in 0..=2000_u16 {
            let (_, sweep) = arc(Motion::ChasingArc.pose(f32::from(step) / 2000.));
            assert!(
                (adw::MIN_ARC - 0.001..=adw::MAX_ARC + 0.001).contains(&sweep),
                "{step}: {sweep}"
            );
        }
    }

    #[test]
    fn the_gnome_motion_repeats_after_its_turns() {
        assert_eq!(Motion::ChasingArc.period().as_millis(), 63_600);
        let first = arc(Motion::ChasingArc.pose(0.));
        let last = arc(Motion::ChasingArc.pose(1.));
        assert!(same(first.0, PI * 0.35), "{first:?}");
        assert!((first.1 - adw::MIN_ARC).abs() < 0.001, "{first:?}");
        assert!((first.1 - last.1).abs() < 0.001, "{first:?} {last:?}");
        // Where a cycle ends, the arc of the source steps forward by its least length.
        assert!(same(last.0 + adw::MIN_ARC, first.0), "{first:?} {last:?}");
    }

    #[test]
    fn a_still_gnome_spinner_takes_the_pose_of_libadwaita() {
        // Worked out apart from this code, from the formulas of the source at 0.75π.
        let (from, sweep) = arc(Motion::ChasingArc.still());
        assert!(same(from, 3.0917), "{from}");
        assert!((sweep - 1.7527).abs() < 0.001, "{sweep}");
    }

    #[test]
    fn the_spokes_go_round_one_at_a_time() {
        for (time, head) in [(0., 0), (0.12, 0), (0.13, 1), (0.5, 4), (0.99, 7), (1., 0)] {
            assert_eq!(Motion::Spokes.pose(time), Pose::Spokes { head }, "{time}");
        }
        // 12 o'clock, then 3 o'clock.
        assert!(same(spoke_angle(0), -PI / 2.));
        assert!(same(spoke_angle(2), 0.));
    }

    #[test]
    fn the_spokes_fade_behind_the_head() {
        let head = 2;
        assert!((spoke_opacity(head, head) - 0.55).abs() < 0.001);
        // The one it has just left, then back around to the one it takes next.
        for behind in 1..SPOKES {
            let spoke = (head + SPOKES - behind) % SPOKES;
            let before = (spoke + 1) % SPOKES;
            assert!(
                spoke_opacity(spoke, head) < spoke_opacity(before, head),
                "{spoke}"
            );
        }
        assert!((spoke_opacity(head + 1, head) - 0.06).abs() < 0.001);
    }

    #[test]
    fn the_strokes_stay_inside_the_box() {
        for motion in [Motion::Spokes, Motion::GrowingArc, Motion::ChasingArc] {
            for side in [16., 32., 64., 200.] {
                let reach = motion.reach(side);
                assert!(reach.outer + reach.width / 2. <= side / 2., "{motion:?}");
                assert!(reach.width > 0., "{motion:?} {side}");
            }
        }
    }

    #[test]
    fn the_gnome_ring_takes_the_sizes_of_libadwaita() {
        for (side, radius, width) in [(16., 7., 2.), (64., 28., 8.), (200., 28., 8.)] {
            let reach = Motion::ChasingArc.reach(side);
            assert_eq!((reach.outer, reach.width), (radius, width), "{side}");
        }
        let windows = Motion::GrowingArc.reach(32.);
        assert_eq!((windows.outer, windows.width), (14., 3.));
    }
}
