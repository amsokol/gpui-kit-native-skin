//! What a radio button looks like in each skin: a check box that is round, with a dot for
//! its mark. The values and where they come from are in `reference/radio.md`: change them
//! together.

use crate::Skin;
use crate::checkbox::look::{CheckboxLook, checkbox_look};
use crate::look::Palette;

/// The diameter of the dot of a checked radio button in each state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Dot {
    pub(crate) rest: f32,
    pub(crate) hover: f32,
    pub(crate) pressed: f32,
    pub(crate) disabled: f32,
}

impl Dot {
    /// A dot of the same size in every state.
    fn fixed(size: f32) -> Self {
        Self {
            rest: size,
            hover: size,
            pressed: size,
            disabled: size,
        }
    }
}

/// Between the radio buttons of a group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Spacing {
    /// In a column.
    pub(crate) vertical: f32,
    /// In a row.
    pub(crate) horizontal: f32,
}

/// Everything needed to draw one radio button, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RadioLook {
    /// The circle, the label and the ring: those of a check box, where the systems draw
    /// both alike. Its check mark and dash are not drawn; a mark's color is the dot's.
    pub(crate) circle: CheckboxLook,
    pub(crate) dot: Dot,
    /// The diameter of the dot that an empty circle shows while pressed, where it does.
    pub(crate) pressed_empty_dot: Option<f32>,
    pub(crate) spacing: Spacing,
}

/// The look of a radio button of `skin`, with a label or without.
pub(crate) fn radio_look(skin: Skin, labeled: bool, palette: Palette) -> RadioLook {
    let mut circle = checkbox_look(skin, labeled, palette);
    circle.radius = circle.size / 2.;
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(&circle),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(&circle),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(&circle),
    }
}

/// The values of Apple's macOS 27 UI kit; the spacing is an estimate
/// (`reference/radio.md`).
#[cfg(feature = "macos")]
fn mac(circle: &CheckboxLook) -> RadioLook {
    let mut circle = *circle;
    // The label stands closer to a circle than to a box.
    circle.gap = 3.;
    RadioLook {
        circle,
        dot: Dot::fixed(4.8),
        pressed_empty_dot: None,
        spacing: Spacing {
            vertical: 6.,
            horizontal: 12.,
        },
    }
}

#[cfg(feature = "windows")]
fn windows(circle: &CheckboxLook) -> RadioLook {
    let mut circle = *circle;
    // Unlike a check mark, the dot keeps its color when pressed and disabled.
    let dot = circle.on.rest.mark;
    circle.on.hover.mark = dot;
    circle.on.pressed.mark = dot;
    circle.on.disabled.mark = dot;
    RadioLook {
        circle,
        dot: Dot {
            rest: 12.,
            hover: 14.,
            pressed: 10.,
            disabled: 14.,
        },
        pressed_empty_dot: Some(4.),
        spacing: Spacing {
            vertical: 12.,
            horizontal: 20.,
        },
    }
}

#[cfg(feature = "adwaita")]
fn adwaita(circle: &CheckboxLook) -> RadioLook {
    let mut circle = *circle;
    // A check button in a group has round ends, and so has its ring.
    if let Some(area) = &mut circle.focus_around {
        area.radius = 999.;
    }
    RadioLook {
        circle,
        dot: Dot::fixed(8.),
        pressed_empty_dot: None,
        spacing: Spacing {
            vertical: 8.,
            horizontal: 8.,
        },
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::radio_look;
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
    fn each_skin_has_a_circle_and_a_dot_of_its_own() {
        let sizes = SKINS.map(|skin| {
            let look = radio_look(skin, true, palette(false));
            (look.circle.size, look.circle.radius, look.dot.rest)
        });
        assert_eq!(sizes, [(16., 8., 4.8), (20., 10., 12.), (20., 10., 8.)]);
    }

    #[test]
    fn the_dot_stays_inside_the_circle() {
        for skin in SKINS {
            let look = radio_look(skin, true, palette(false));
            let room = look.circle.size - 2. * look.circle.border;
            let dot = look.dot;
            for size in [dot.rest, dot.hover, dot.pressed, dot.disabled] {
                assert!(size < room, "{skin:?} {size}");
            }
        }
    }

    #[test]
    fn checked_differs_from_empty() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = radio_look(skin, true, palette(dark)).circle;
                assert_ne!(look.on.rest, look.off.rest, "{skin:?} {dark}");
                assert_ne!(look.on.disabled, look.on.rest, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn only_windows_changes_the_dot_and_shows_one_in_a_pressed_empty_circle() {
        for skin in SKINS {
            let look = radio_look(skin, true, palette(false));
            let windows = skin == Skin::Windows;
            assert_eq!(look.dot.hover > look.dot.rest, windows, "{skin:?}");
            assert_eq!(look.dot.pressed < look.dot.rest, windows, "{skin:?}");
            assert_eq!(look.pressed_empty_dot.is_some(), windows, "{skin:?}");
        }
    }

    #[test]
    fn the_windows_dot_keeps_its_color() {
        for dark in [false, true] {
            let on = radio_look(Skin::Windows, true, palette(dark)).circle.on;
            for paint in [on.hover, on.pressed, on.disabled] {
                assert_eq!(paint.mark, on.rest.mark, "{dark}");
            }
        }
    }

    #[test]
    fn the_gnome_ring_has_round_ends() {
        let area = radio_look(Skin::Adwaita, true, palette(false))
            .circle
            .focus_around
            .unwrap();
        assert!(area.radius > 100.);
    }
}
