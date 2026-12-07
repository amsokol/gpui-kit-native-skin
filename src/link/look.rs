//! What a link looks like in each skin. The values and where they come from are in
//! `reference/link.md`: change them together.

use gpui::{Hsla, transparent_black};

use crate::Skin;
#[cfg(any(feature = "windows", feature = "adwaita"))]
use crate::look::argb;
#[cfg(feature = "adwaita")]
use crate::look::standalone;
use crate::look::{FocusRing, Palette};
#[cfg(any(feature = "macos", feature = "windows"))]
use crate::look::{black, look, white};

/// The colors of a link in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LinkPaint {
    pub(crate) text: Hsla,
    pub(crate) background: Hsla,
}

/// Everything needed to draw one link, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct LinkLook {
    pub(crate) text_size: f32,
    pub(crate) height: f32,
    /// The padding left and right of the content.
    pub(crate) padding: f32,
    pub(crate) radius: f32,
    pub(crate) underline: bool,
    pub(crate) rest: LinkPaint,
    pub(crate) hover: LinkPaint,
    pub(crate) pressed: LinkPaint,
    pub(crate) disabled: LinkPaint,
    /// Of the whole disabled link, over its colors.
    pub(crate) disabled_opacity: f32,
    pub(crate) focus: FocusRing,
}

pub(crate) fn link_look(skin: Skin, palette: Palette) -> LinkLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

fn paint(text: Hsla, background: Hsla) -> LinkPaint {
    LinkPaint { text, background }
}

/// Estimates: Apple publishes no values for a link (`reference/link.md`).
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> LinkLook {
    let Palette { dark, accent, .. } = palette;
    let clear = transparent_black();
    // As a primary button darkens, or lightens, while pressed.
    let shade = if dark { white(0.1) } else { black(0.15) };
    LinkLook {
        text_size: 13.,
        // The line of 13 px text.
        height: 16.,
        padding: 0.,
        radius: 4.,
        underline: false,
        rest: paint(accent, clear),
        hover: paint(accent, clear),
        pressed: paint(accent.blend(shade), clear),
        disabled: paint(accent.opacity(0.4), clear),
        disabled_opacity: 1.,
        focus: look(Skin::Mac, false, palette).focus,
    }
}

/// The `HyperlinkButton` of `WinUI`.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> LinkLook {
    let Palette { dark, accent, .. } = palette;
    let clear = transparent_black();
    // Windows derives the shades from the system accent; these are estimates of them.
    let lightness = |share: f32| Hsla {
        l: accent.l * share,
        ..accent
    };
    // `AccentTextFillColor` Primary, Secondary, Tertiary and Disabled, and
    // `SubtleFillColor` Secondary and Tertiary.
    let (rest, hover, pressed, disabled, over, down) = if dark {
        let light3 = accent.blend(white(0.6));
        let light2 = accent.blend(white(0.4));
        let (disabled, over, down) = (0x5dff_ffff, 0x0fff_ffff, 0x0aff_ffff);
        (light3, light3, light2, disabled, over, down)
    } else {
        let (dark2, dark3, dark1) = (lightness(0.75), lightness(0.6), lightness(0.9));
        let (disabled, over, down) = (0x5c00_0000, 0x0900_0000, 0x0600_0000);
        (dark2, dark3, dark1, disabled, over, down)
    };
    LinkLook {
        text_size: 14.,
        // As a button: `ButtonPadding` 11,5,11,6 and the border of 1, here transparent.
        height: 32.,
        padding: 12.,
        // `ControlCornerRadius`.
        radius: 4.,
        underline: false,
        rest: paint(rest, clear),
        hover: paint(hover, argb(over)),
        pressed: paint(pressed, argb(down)),
        disabled: paint(argb(disabled), clear),
        disabled_opacity: 1.,
        focus: look(Skin::Windows, false, palette).focus,
    }
}

/// libadwaita's `button.link`, as `GtkLinkButton` with a label is.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> LinkLook {
    let Palette { dark, accent, .. } = palette;
    let clear = transparent_black();
    // The window's text color.
    let text = if dark {
        gpui::white()
    } else {
        argb(0xcc00_0006)
    };
    let link = standalone(accent, dark);
    // `HSL(from $link_color h calc(s * 1.1) calc(l * 1.1))`.
    let hover = Hsla {
        s: (link.s * 1.1).min(1.),
        l: (link.l * 1.1).min(1.),
        ..link
    };
    LinkLook {
        // 11 pt, GNOME's default.
        text_size: 14.67,
        height: 34.,
        // That of a button with text alone, `.text-button`.
        padding: 17.,
        radius: 9.,
        underline: true,
        rest: paint(link, clear),
        hover: paint(hover, clear),
        pressed: paint(link, clear),
        // `--disabled-opacity`, once for the color and once for the button.
        disabled: paint(text.opacity(0.5), clear),
        disabled_opacity: 0.5,
        // Inside, as on a button.
        focus: FocusRing {
            color: link.opacity(0.5),
            width: 2.,
            offset: -2.,
            inner: None,
        },
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Hsla, Rgba, rgb};

    use super::link_look;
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

    fn close(color: Hsla, expected: u32) {
        let color = Rgba::from(color);
        let expected_color = rgb(expected);
        for (channel, wanted) in [
            (color.r, expected_color.r),
            (color.g, expected_color.g),
            (color.b, expected_color.b),
        ] {
            assert!(
                (channel - wanted).abs() <= 1.5 / 255.,
                "{color:?} is not #{expected:06x}"
            );
        }
    }

    /// The values in libadwaita's documentation of its CSS variables.
    #[test]
    fn the_adwaita_accent_is_the_one_libadwaita_documents() {
        let blue = rgb(0x0035_84e4).into();
        close(standalone(blue, false), 0x0004_61be);
        close(standalone(blue, true), 0x0081_d0ff);
        let green = rgb(0x003a_944a).into();
        close(standalone(green, false), 0x0015_772e);
        close(standalone(green, true), 0x008d_e698);
    }

    #[test]
    fn only_adwaita_underlines() {
        for skin in SKINS {
            let look = link_look(skin, palette(false));
            assert_eq!(look.underline, skin == Skin::Adwaita, "{skin:?}");
        }
    }

    #[test]
    fn only_windows_fills_the_link_under_the_pointer() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = link_look(skin, palette(dark));
                let filled = skin == Skin::Windows;
                assert_eq!(look.rest.background.a, 0., "{skin:?} {dark}");
                assert_eq!(look.disabled.background.a, 0., "{skin:?} {dark}");
                assert_eq!(look.hover.background.a > 0., filled, "{skin:?} {dark}");
                assert_eq!(look.pressed.background.a > 0., filled, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn the_states_differ_as_in_the_system() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = link_look(skin, palette(dark));
                assert_ne!(look.disabled, look.rest, "{skin:?} {dark}");
                // Adwaita alone returns to the resting color while pressed.
                let same = skin == Skin::Adwaita;
                assert_eq!(look.pressed == look.rest, same, "{skin:?} {dark}");
                // A Mac does nothing under the pointer but change its cursor.
                let still = skin == Skin::Mac;
                assert_eq!(look.hover == look.rest, still, "{skin:?} {dark}");
            }
        }
    }
}
