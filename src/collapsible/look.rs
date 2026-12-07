//! What a collapsible looks like in each skin. The values and where they come from are
//! in `reference/collapsible.md`: change them together.

use std::time::Duration;

use gpui::base::{Easing, Transition};
#[cfg(feature = "adwaita")]
use gpui::{BoxShadow, point, px};
use gpui::{FontWeight, Hsla, transparent_black};

use crate::Skin;
#[cfg(any(feature = "windows", feature = "adwaita"))]
use crate::look::argb;
#[cfg(any(feature = "macos", feature = "windows"))]
use crate::look::look;
#[cfg(feature = "adwaita")]
use crate::look::standalone;
use crate::look::{FocusRing, Palette};
#[cfg(feature = "macos")]
use crate::look::{black, white};

// The chevrons, drawn on a grid of their size. GPUI takes only their shape.

/// macOS, 10 px, closed and open.
#[cfg(feature = "macos")]
const MAC_CHEVRONS: [&[u8]; 2] = [
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
<path d="M3 1.5 7 5 3 8.5" fill="none" stroke="currentColor" stroke-width="1.5"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
<path d="M1.5 3 5 7 8.5 3" fill="none" stroke="currentColor" stroke-width="1.5"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
];
/// Windows, 12 px, closed and open.
#[cfg(feature = "windows")]
const WINDOWS_CHEVRONS: [&[u8]; 2] = [
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">
<path d="M2 4 6 8 10 4" fill="none" stroke="currentColor" stroke-width="1"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">
<path d="M2 8 6 4 10 8" fill="none" stroke="currentColor" stroke-width="1"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
];
/// GNOME, 16 px, closed and open.
#[cfg(feature = "adwaita")]
const ADWAITA_CHEVRONS: [&[u8]; 2] = [
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
<path d="M4 6 8 10 12 6" fill="none" stroke="currentColor" stroke-width="2"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
    br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
<path d="M4 10 8 6 12 10" fill="none" stroke="currentColor" stroke-width="2"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#,
];

/// The sign that says whether the content shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Chevron {
    pub(crate) shape: &'static [u8],
    /// The side of its square.
    pub(crate) size: f32,
    pub(crate) color: Hsla,
    /// Before the title, or else at the end of the header.
    pub(crate) leading: bool,
}

/// A square around the chevron that is filled while the header is under the pointer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ChevronBox {
    pub(crate) side: f32,
    pub(crate) radius: f32,
    pub(crate) hover: Hsla,
    pub(crate) pressed: Hsla,
}

/// The line that is clicked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Header {
    pub(crate) height: f32,
    /// Across the whole width, or else as wide as its content.
    pub(crate) full_width: bool,
    pub(crate) padding_left: f32,
    pub(crate) padding_right: f32,
    /// Between the title and the chevron.
    pub(crate) gap: f32,
    pub(crate) background: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) pressed: Hsla,
    pub(crate) border: f32,
    pub(crate) border_color: Hsla,
    pub(crate) radius: f32,
    pub(crate) text: Hsla,
    pub(crate) text_size: f32,
    pub(crate) text_weight: FontWeight,
}

/// What lies under the header while open.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Content {
    pub(crate) background: Hsla,
    /// The width of its border at the sides and the bottom.
    pub(crate) border: f32,
    /// The width of the line between it and the header.
    pub(crate) separator: f32,
    pub(crate) border_color: Hsla,
    /// Of its bottom corners.
    pub(crate) radius: f32,
    pub(crate) padding_left: f32,
    pub(crate) padding_right: f32,
    pub(crate) padding_top: f32,
    pub(crate) padding_bottom: f32,
    pub(crate) min_height: f32,
}

/// A box around the header and the content.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Card {
    pub(crate) background: Hsla,
    pub(crate) radius: f32,
    pub(crate) shadow: Vec<gpui::BoxShadow>,
}

/// Everything needed to draw one collapsible, in pixels.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct CollapsibleLook {
    pub(crate) header: Header,
    pub(crate) chevron: Chevron,
    pub(crate) chevron_box: Option<ChevronBox>,
    pub(crate) content: Content,
    pub(crate) card: Option<Card>,
    /// Of the header, while disabled: its title and chevron.
    pub(crate) disabled_text: Hsla,
    /// Of the whole header, over its colors.
    pub(crate) disabled_opacity: f32,
    pub(crate) focus: FocusRing,
}

pub(crate) fn collapsible_look(skin: Skin, open: bool, palette: Palette) -> CollapsibleLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(open, palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(open, palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(open, palette),
    }
}

/// How the content moves while it opens, or closes.
pub(crate) fn motion(skin: Skin, open: bool) -> Transition {
    // Only Windows tells opening from closing.
    #[cfg(not(feature = "windows"))]
    let _ = open;
    let (millis, easing) = match skin {
        // An estimate.
        #[cfg(feature = "macos")]
        Skin::Mac => (250, Easing::EaseInOut),
        // WinUI's `Expander`.
        #[cfg(feature = "windows")]
        Skin::Windows => {
            if open {
                (333, bezier(0., 0., 0., 1.))
            } else {
                (167, bezier(1., 1., 0., 1.))
            }
        }
        // `GtkRevealer`: ease-out cubic.
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => (250, bezier(0.215, 0.61, 0.355, 1.)),
    };
    Transition::new(Duration::from_millis(millis)).easing(easing)
}

#[cfg(any(feature = "windows", feature = "adwaita"))]
fn bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> Easing {
    Easing::CubicBezier { x1, y1, x2, y2 }
}

/// The disclosure row of Apple's macOS 27 UI kit; what it lacks is estimated
/// (`reference/collapsible.md`).
#[cfg(feature = "macos")]
fn mac(open: bool, palette: Palette) -> CollapsibleLook {
    let (text, disabled) = if palette.dark {
        (gpui::white(), white(0.25))
    } else {
        (black(0.85), black(0.25))
    };
    let clear = transparent_black();
    let [closed, opened] = MAC_CHEVRONS;
    CollapsibleLook {
        header: Header {
            height: 20.,
            full_width: false,
            padding_left: 0.,
            padding_right: 0.,
            // The title begins 18 px from the start.
            gap: 8.,
            background: clear,
            hover: clear,
            pressed: clear,
            border: 0.,
            border_color: clear,
            radius: 4.,
            text,
            text_size: 13.,
            text_weight: FontWeight::MEDIUM,
        },
        chevron: Chevron {
            shape: if open { opened } else { closed },
            size: 10.,
            color: text,
            leading: true,
        },
        chevron_box: None,
        content: Content {
            background: clear,
            border: 0.,
            separator: 0.,
            border_color: clear,
            radius: 0.,
            padding_left: 18.,
            padding_right: 0.,
            padding_top: 8.,
            padding_bottom: 0.,
            min_height: 0.,
        },
        card: None,
        disabled_text: disabled,
        disabled_opacity: 1.,
        focus: look(Skin::Mac, false, palette).focus,
    }
}

/// The `Expander` of `WinUI`.
#[cfg(feature = "windows")]
fn windows(open: bool, palette: Palette) -> CollapsibleLook {
    // `CardBackgroundFillColor` Default and Secondary, `CardStrokeColorDefault`,
    // `TextFillColor` Primary and Disabled, `SubtleFillColor` Secondary and Tertiary.
    let colors = if palette.dark {
        [
            0x0dff_ffff,
            0x08ff_ffff,
            0x1900_0000,
            0xffff_ffff,
            0x5dff_ffff,
            0x0fff_ffff,
            0x0aff_ffff,
        ]
    } else {
        [
            0xb3ff_ffff,
            0x80f6_f6f6,
            0x0f00_0000,
            0xe400_0000,
            0x5c00_0000,
            0x0900_0000,
            0x0600_0000,
        ]
    };
    let [card, secondary, stroke, text, disabled, over, down] = colors.map(argb);
    let [closed, opened] = WINDOWS_CHEVRONS;
    CollapsibleLook {
        header: Header {
            height: 48.,
            full_width: true,
            padding_left: 16.,
            padding_right: 8.,
            // `ExpanderChevronMargin`'s left side.
            gap: 20.,
            background: card,
            hover: card,
            pressed: card,
            border: 1.,
            border_color: stroke,
            // `ControlCornerRadius`.
            radius: 4.,
            text,
            text_size: 14.,
            text_weight: FontWeight::NORMAL,
        },
        chevron: Chevron {
            shape: if open { opened } else { closed },
            size: 12.,
            color: text,
            leading: false,
        },
        chevron_box: Some(ChevronBox {
            side: 32.,
            radius: 4.,
            hover: over,
            pressed: down,
        }),
        content: Content {
            background: secondary,
            border: 1.,
            separator: 0.,
            border_color: stroke,
            radius: 4.,
            padding_left: 16.,
            padding_right: 16.,
            padding_top: 16.,
            padding_bottom: 16.,
            min_height: 48.,
        },
        card: None,
        disabled_text: disabled,
        disabled_opacity: 1.,
        focus: look(Skin::Windows, false, palette).focus,
    }
}

/// libadwaita's `AdwExpanderRow` in a boxed list.
#[cfg(feature = "adwaita")]
fn adwaita(open: bool, palette: Palette) -> CollapsibleLook {
    let Palette { dark, accent, .. } = palette;
    let clear = transparent_black();
    // `--card-fg-color`, `--card-bg-color` and `--card-shade-color`.
    let (text, card, shade) = if dark {
        (gpui::white(), argb(0x14ff_ffff), argb(0x5c00_0006))
    } else {
        (argb(0xcc00_0006), gpui::white(), argb(0x1200_0006))
    };
    let shadow = |y, blur, spread, alpha| BoxShadow {
        color: argb(0xff00_0006).opacity(alpha),
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    };
    let [closed, opened] = ADWAITA_CHEVRONS;
    CollapsibleLook {
        header: Header {
            // 50 px, and the row's padding of 2.
            height: 54.,
            full_width: true,
            padding_left: 14.,
            padding_right: 14.,
            // 6 px between the two, and the arrow's own margin of 3.
            gap: 9.,
            background: clear,
            hover: text.opacity(0.03),
            pressed: text.opacity(0.08),
            border: 0.,
            border_color: clear,
            // `$card_radius`.
            radius: 12.,
            text,
            // 11 pt, GNOME's default.
            text_size: 14.67,
            text_weight: FontWeight::NORMAL,
        },
        chevron: Chevron {
            shape: if open { opened } else { closed },
            size: 16.,
            // Dimmed, and in the accent while open.
            color: if open {
                standalone(accent, dark)
            } else {
                text.opacity(0.55)
            },
            leading: false,
        },
        chevron_box: None,
        content: Content {
            background: shade.opacity(0.5),
            border: 0.,
            separator: 1.,
            border_color: shade,
            radius: 12.,
            padding_left: 14.,
            padding_right: 14.,
            padding_top: 12.,
            padding_bottom: 12.,
            min_height: 0.,
        },
        card: Some(Card {
            background: card,
            radius: 12.,
            shadow: vec![
                shadow(0., 0., 1., 0.03),
                shadow(1., 3., 1., 0.07),
                shadow(2., 6., 2., 0.03),
            ],
        }),
        disabled_text: text,
        disabled_opacity: 0.5,
        // Half inside the row.
        focus: FocusRing {
            color: standalone(accent, dark).opacity(0.5),
            width: 2.,
            offset: -1.,
            inner: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::collapsible_look;
    use crate::Skin;
    use crate::look::{Palette, standalone};

    const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

    fn palette(dark: bool) -> Palette {
        Palette {
            dark,
            accent: rgb(0x0035_84e4).into(),
            accent_foreground: gpui::white(),
            background: gpui::white(),
        }
    }

    #[test]
    fn the_chevron_says_whether_it_is_open() {
        for skin in SKINS {
            let closed = collapsible_look(skin, false, palette(false)).chevron;
            let open = collapsible_look(skin, true, palette(false)).chevron;
            assert_ne!(closed.shape, open.shape, "{skin:?}");
            assert_eq!(closed.leading, skin == Skin::Mac, "{skin:?}");
        }
    }

    #[test]
    fn adwaita_alone_paints_the_open_chevron_in_the_accent() {
        for dark in [false, true] {
            let palette = palette(dark);
            let closed = collapsible_look(Skin::Adwaita, false, palette).chevron;
            let open = collapsible_look(Skin::Adwaita, true, palette).chevron;
            assert_eq!(open.color, standalone(palette.accent, dark), "{dark}");
            assert_ne!(closed.color, open.color, "{dark}");
            for skin in [Skin::Mac, Skin::Windows] {
                let closed = collapsible_look(skin, false, palette).chevron;
                let open = collapsible_look(skin, true, palette).chevron;
                assert_eq!(closed.color, open.color, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn each_system_fills_what_it_does_under_the_pointer() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = collapsible_look(skin, false, palette(dark));
                let row = look.header.hover != look.header.background;
                assert_eq!(row, skin == Skin::Adwaita, "{skin:?} {dark}");
                let square = look.chevron_box.is_some();
                assert_eq!(square, skin == Skin::Windows, "{skin:?} {dark}");
                assert_eq!(look.card.is_some(), skin == Skin::Adwaita, "{skin:?}");
            }
        }
    }
}
