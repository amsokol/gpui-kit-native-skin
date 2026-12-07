//! What a button looks like in each skin, and the closed face of a select, which each
//! system draws as a button, as it does a toggle. The values and where they come from
//! are in `reference/button.md` and `reference/toggle.md`: change them together.

#[cfg(feature = "adwaita")]
use gpui::Rgba;
use gpui::{FontWeight, Hsla, rgb, rgba, transparent_black};

use crate::Skin;

/// The colors of the application that a look depends on.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Palette {
    pub(crate) dark: bool,
    /// The theme's `primary` color.
    pub(crate) accent: Hsla,
    /// What the theme writes on the accent.
    pub(crate) accent_foreground: Hsla,
    /// The window's background, which is opaque.
    pub(crate) background: Hsla,
}

/// The colors of a button in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Paint {
    pub(crate) background: Hsla,
    pub(crate) foreground: Hsla,
    pub(crate) border: Hsla,
}

/// The side of a button that has a second border line, as Windows draws its elevation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Side {
    Top,
    Bottom,
}

/// The ring around a button focused by the keyboard.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FocusRing {
    pub(crate) color: Hsla,
    pub(crate) width: f32,
    /// From the button's edge to the ring; negative draws the ring inside the button.
    pub(crate) offset: f32,
    /// A ring of 1 px right outside the edge, within the gap.
    pub(crate) inner: Option<Hsla>,
}

/// A focus ring around a whole control: how far its outer edge is past the control, to
/// the sides and above and below, and the corner radius of what it rings.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FocusArea {
    pub(crate) x: f32,
    pub(crate) y: f32,
    pub(crate) radius: f32,
}

/// How much of itself a disabled control keeps: the switch of macOS, and the switch,
/// check box and slider of GNOME.
pub(crate) const DISABLED_OPACITY: f32 = 0.5;

/// A part that lies on another part of a disabled control, such as a thumb on its track.
/// The systems fade a disabled control as one picture over the window. GPUI fades each
/// part on its own, which would show the part below through this one, so it takes the
/// color it would have over the window's background, and stays opaque.
pub(crate) fn faded_on_top(color: Hsla, background: Hsla) -> Hsla {
    background.blend(color.opacity(DISABLED_OPACITY))
}

/// The size and shape of a button, in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Metrics {
    pub(crate) height: f32,
    pub(crate) radius: f32,
    pub(crate) border: f32,
    /// The padding left and right of a label alone.
    pub(crate) padding: f32,
    /// The padding left and right of an icon with a label.
    pub(crate) padding_with_icon: f32,
    /// Between the icon and the label.
    pub(crate) gap: f32,
    pub(crate) text_size: f32,
    pub(crate) text_weight: FontWeight,
    pub(crate) icon_size: f32,
}

/// Everything needed to draw one button.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Look {
    pub(crate) metrics: Metrics,
    pub(crate) rest: Paint,
    pub(crate) hover: Paint,
    pub(crate) pressed: Paint,
    pub(crate) disabled: Paint,
    /// The opacity of the whole disabled button.
    pub(crate) disabled_opacity: f32,
    /// A second line over the border of an enabled button that is not pressed.
    pub(crate) edge: Option<(Side, Hsla)>,
    pub(crate) focus: FocusRing,
}

/// The look of a button of `skin`, `primary` or not.
pub(crate) fn look(skin: Skin, primary: bool, palette: Palette) -> Look {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(primary, palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(primary, palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(primary, palette),
    }
}

/// The look of a toggle of `skin`, `on` or not: a button's shape in colors of its own.
pub(crate) fn toggle_look(skin: Skin, on: bool, palette: Palette) -> Look {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac_toggle(on, palette),
        // WinUI's `ToggleButton` has the colors of a button, and of an accent one while
        // it is on.
        #[cfg(feature = "windows")]
        Skin::Windows => windows(on, palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita_toggle(on, palette),
    }
}

/// An opaque color, `0xRRGGBB`.
pub(crate) fn solid(value: u32) -> Hsla {
    rgb(value).into()
}

/// A color written as XAML writes it, `0xAARRGGBB`.
pub(crate) fn argb(value: u32) -> Hsla {
    rgba(value.rotate_left(8)).into()
}

/// libadwaita's standalone accent, `--accent-color`, which is readable as text: the
/// accent with its `OKLab` lightness at most 0.5 in the light style, and at least 0.85
/// in the dark one.
#[cfg(feature = "adwaita")]
pub(crate) fn standalone(accent: Hsla, dark: bool) -> Hsla {
    fn linear(channel: f32) -> f32 {
        if channel <= 0.040_45 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    }
    // Colors out of sRGB are clipped to it, as GTK does.
    fn encoded(channel: f32) -> f32 {
        let channel = channel.clamp(0., 1.);
        if channel <= 0.003_130_8 {
            channel * 12.92
        } else {
            1.055 * channel.powf(1. / 2.4) - 0.055
        }
    }
    fn dot(row: [f32; 3], vector: [f32; 3]) -> f32 {
        let [first, second, third] = vector;
        row[0] * first + row[1] * second + row[2] * third
    }
    fn apply(matrix: [[f32; 3]; 3], vector: [f32; 3]) -> [f32; 3] {
        matrix.map(|row| dot(row, vector))
    }

    let color = Rgba::from(accent);
    let rgb = [color.r, color.g, color.b].map(linear);
    // Björn Ottosson's matrices: https://bottosson.github.io/posts/oklab/
    let cones = apply(
        [
            [0.412_221_46, 0.536_332_55, 0.051_445_995],
            [0.211_903_5, 0.680_699_5, 0.107_396_96],
            [0.088_302_46, 0.283_718_85, 0.629_978_7],
        ],
        rgb,
    )
    .map(f32::cbrt);
    let [lightness, green_red, blue_yellow] = apply(
        [
            [0.210_454_26, 0.793_617_8, -0.004_072_047],
            [1.977_998_5, -2.428_592_2, 0.450_593_7],
            [0.025_904_037, 0.782_771_77, -0.808_675_77],
        ],
        cones,
    );
    let lightness = if dark {
        lightness.max(0.85)
    } else {
        lightness.min(0.5)
    };
    let cones = apply(
        [
            [1., 0.396_337_78, 0.215_803_76],
            [1., -0.105_561_346, -0.063_854_17],
            [1., -0.089_484_18, -1.291_485_5],
        ],
        [lightness, green_red, blue_yellow],
    )
    .map(|cone| cone * cone * cone);
    let [red, green, blue] = apply(
        [
            [4.076_741_7, -3.307_711_6, 0.230_969_94],
            [-1.268_438, 2.609_757_4, -0.341_319_38],
            [-0.004_196_086_3, -0.703_418_6, 1.707_614_7],
        ],
        cones,
    )
    .map(encoded);
    Rgba {
        r: red,
        g: green,
        b: blue,
        a: color.a,
    }
    .into()
}

pub(crate) fn black(alpha: f32) -> Hsla {
    gpui::black().opacity(alpha)
}

pub(crate) fn white(alpha: f32) -> Hsla {
    gpui::white().opacity(alpha)
}

fn paint(background: Hsla, foreground: Hsla, border: Hsla) -> Paint {
    Paint {
        background,
        foreground,
        border,
    }
}

/// The values of Apple's macOS 27 UI kit (`reference/button.md`).
#[cfg(feature = "macos")]
fn mac(primary: bool, palette: Palette) -> Look {
    let Palette {
        dark,
        accent,
        accent_foreground,
        ..
    } = palette;
    let clear = transparent_black();
    let filled = |background, foreground| paint(background, foreground, clear);
    let (rest, pressed, disabled) = if primary {
        let shade = if dark { white(0.1) } else { black(0.15) };
        (
            filled(accent, accent_foreground),
            filled(accent.blend(shade), accent_foreground),
            filled(accent.opacity(0.4), accent_foreground.opacity(0.5)),
        )
    } else if dark {
        let text = gpui::white();
        (
            filled(white(0.07), text),
            filled(white(0.16), text),
            filled(white(0.04), white(0.25)),
        )
    } else {
        let text = solid(0x0036_3636);
        (
            filled(black(0.08), text),
            filled(black(0.16), text),
            filled(black(0.04), black(0.25)),
        )
    };
    Look {
        metrics: Metrics {
            height: 24.,
            radius: 6.,
            border: 0.,
            padding: 16.,
            padding_with_icon: 12.,
            gap: 4.,
            text_size: 13.,
            text_weight: FontWeight::MEDIUM,
            icon_size: 14.,
        },
        rest,
        hover: rest,
        pressed,
        disabled,
        disabled_opacity: 1.,
        edge: None,
        focus: FocusRing {
            color: accent.opacity(0.25),
            width: 3.5,
            offset: 0.,
            inner: Some(accent.opacity(0.15)),
        },
    }
}

/// The "Toggle" buttons of Apple's macOS 27 UI kit (`reference/toggle.md`): a push
/// button's shape, tinted with the accent while on.
#[cfg(feature = "macos")]
fn mac_toggle(on: bool, palette: Palette) -> Look {
    let Palette { dark, accent, .. } = palette;
    let clear = transparent_black();
    let filled = |background, foreground| paint(background, foreground, clear);
    let (rest, pressed, disabled) = if on {
        (
            filled(accent.opacity(0.06), accent),
            filled(accent.opacity(0.16), accent),
            filled(accent.opacity(0.02), accent.opacity(0.4)),
        )
    } else {
        let (fill, text, faded): (fn(f32) -> Hsla, _, _) = if dark {
            (white, gpui::white(), white(0.25))
        } else {
            (black, black(0.85), black(0.25))
        };
        (
            filled(fill(0.05), text),
            filled(fill(0.13), text),
            filled(fill(0.02), faded),
        )
    };
    Look {
        rest,
        hover: rest,
        pressed,
        disabled,
        ..mac(false, palette)
    }
}

#[cfg(feature = "windows")]
fn windows(primary: bool, palette: Palette) -> Look {
    let Palette { dark, accent, .. } = palette;
    let clear = transparent_black();
    // Windows derives these shades from the system accent; these are estimates of them.
    let fill = if dark {
        accent.blend(white(0.4))
    } else {
        Hsla {
            l: accent.l * 0.9,
            ..accent
        }
    };
    let (rest, hover, pressed, disabled, edge) = match (primary, dark) {
        (true, _) => {
            let (text, pressed_text, disabled_fill, disabled_text, edge) = if dark {
                (
                    argb(0xff00_0000),
                    argb(0x8000_0000),
                    argb(0x28ff_ffff),
                    argb(0x87ff_ffff),
                    argb(0x2300_0000),
                )
            } else {
                (
                    argb(0xffff_ffff),
                    argb(0xb3ff_ffff),
                    argb(0x3700_0000),
                    argb(0xffff_ffff),
                    argb(0x6600_0000),
                )
            };
            let rest = paint(fill, text, argb(0x14ff_ffff));
            (
                rest,
                paint(fill.opacity(0.9), text, rest.border),
                paint(fill.opacity(0.8), pressed_text, clear),
                paint(disabled_fill, disabled_text, clear),
                (Side::Bottom, edge),
            )
        }
        (false, true) => {
            let stroke = argb(0x12ff_ffff);
            let text = argb(0xffff_ffff);
            (
                paint(argb(0x0fff_ffff), text, stroke),
                paint(argb(0x15ff_ffff), text, stroke),
                paint(argb(0x08ff_ffff), argb(0xc5ff_ffff), stroke),
                paint(argb(0x0bff_ffff), argb(0x5dff_ffff), stroke),
                (Side::Top, argb(0x18ff_ffff)),
            )
        }
        (false, false) => {
            let stroke = argb(0x0f00_0000);
            let text = argb(0xe400_0000);
            (
                paint(argb(0xb3ff_ffff), text, stroke),
                paint(argb(0x80f9_f9f9), text, stroke),
                paint(argb(0x4df9_f9f9), argb(0x9e00_0000), stroke),
                paint(argb(0x4df9_f9f9), argb(0x5c00_0000), stroke),
                (Side::Bottom, argb(0x2900_0000)),
            )
        }
    };
    let (outer, inner) = if dark {
        (argb(0xffff_ffff), argb(0xb300_0000))
    } else {
        (argb(0xe400_0000), argb(0xb3ff_ffff))
    };
    Look {
        // 32 px: the padding 5 and 6 around a 19 px line of 14 px text, and the border.
        metrics: Metrics {
            height: 32.,
            radius: 4.,
            border: 1.,
            padding: 11.,
            padding_with_icon: 11.,
            gap: 8.,
            text_size: 14.,
            text_weight: FontWeight::NORMAL,
            icon_size: 16.,
        },
        rest,
        hover,
        pressed,
        disabled,
        disabled_opacity: 1.,
        edge: Some(edge),
        focus: FocusRing {
            color: outer,
            width: 2.,
            offset: 1.,
            inner: Some(inner),
        },
    }
}

#[cfg(feature = "adwaita")]
fn adwaita(primary: bool, palette: Palette) -> Look {
    let Palette {
        dark,
        accent,
        accent_foreground,
        ..
    } = palette;
    let clear = transparent_black();
    // The window's text color, which the fills of a button are shares of.
    let text = if dark {
        solid(0x00ff_ffff)
    } else {
        Hsla::from(rgb(0x0000_0006)).opacity(0.8)
    };
    let (rest, hover, pressed) = if primary {
        let shade = Hsla::from(rgb(0x0000_0006)).opacity(0.2);
        let filled = |background| paint(background, accent_foreground, clear);
        (
            filled(accent),
            filled(accent.blend(accent_foreground.opacity(0.1))),
            filled(accent.blend(shade)),
        )
    } else {
        let filled = |share| paint(text.opacity(share), text, clear);
        (filled(0.1), filled(0.15), filled(0.3))
    };
    Look {
        metrics: Metrics {
            height: 34.,
            radius: 9.,
            border: 0.,
            padding: 17.,
            padding_with_icon: 9.,
            // 4 px between the two, and 2 px of the label's own padding.
            gap: 6.,
            // 11 pt, GNOME's default.
            text_size: 14.67,
            text_weight: FontWeight::BOLD,
            icon_size: 16.,
        },
        rest,
        hover,
        pressed,
        disabled: rest,
        disabled_opacity: 0.5,
        edge: None,
        focus: FocusRing {
            color: accent.opacity(0.5),
            width: 2.,
            // Inside a standard button, outside a suggested one.
            offset: if primary { 1. } else { -2. },
            inner: None,
        },
    }
}

/// The `:checked` button of libadwaita: darker than a standard one, which it is while
/// off.
#[cfg(feature = "adwaita")]
fn adwaita_toggle(on: bool, palette: Palette) -> Look {
    let off = adwaita(false, palette);
    if !on {
        return off;
    }
    let text = off.rest.foreground;
    let filled = |share| paint(text.opacity(share), text, transparent_black());
    Look {
        rest: filled(0.3),
        hover: filled(0.35),
        pressed: filled(0.4),
        disabled: filled(0.3),
        ..off
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Hsla, rgb, rgba};

    use super::{Palette, Side, argb, black, look, toggle_look, white};
    use crate::Skin;

    const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

    fn palette(dark: bool) -> Palette {
        Palette {
            dark,
            accent: rgb(0x00E9_5420).into(),
            accent_foreground: gpui::white(),
            background: if dark { gpui::black() } else { gpui::white() },
        }
    }

    #[test]
    fn xaml_colors_have_the_alpha_first() {
        assert_eq!(argb(0x8012_3456), Hsla::from(rgba(0x1234_5680)));
    }

    #[test]
    fn each_skin_has_its_own_height_and_radius() {
        let shapes = SKINS.map(|skin| {
            let metrics = look(skin, false, palette(false)).metrics;
            (metrics.height, metrics.radius)
        });
        assert_eq!(shapes, [(24., 6.), (32., 4.), (34., 9.)]);
    }

    #[test]
    fn primary_is_filled_with_the_accent() {
        for dark in [false, true] {
            let accent = palette(dark).accent;
            for skin in [Skin::Mac, Skin::Adwaita] {
                assert_eq!(look(skin, true, palette(dark)).rest.background, accent);
            }
            let windows = look(Skin::Windows, true, palette(dark)).rest.background;
            let lightness = windows.l - accent.l;
            assert_eq!(lightness > 0., dark, "lighter in dark, darker in light");
        }
    }

    #[test]
    fn pressing_changes_every_button() {
        for skin in SKINS {
            for primary in [false, true] {
                for dark in [false, true] {
                    let look = look(skin, primary, palette(dark));
                    assert_ne!(look.rest, look.pressed, "{skin:?} {primary} {dark}");
                }
            }
        }
    }

    #[test]
    fn a_disabled_button_looks_disabled() {
        for skin in SKINS {
            for primary in [false, true] {
                for dark in [false, true] {
                    let look = look(skin, primary, palette(dark));
                    assert!(
                        look.disabled_opacity < 1. || look.disabled != look.rest,
                        "{skin:?} {primary} {dark}"
                    );
                }
            }
        }
    }

    #[test]
    fn windows_marks_one_edge() {
        let side = |primary, dark| {
            look(Skin::Windows, primary, palette(dark))
                .edge
                .map(|(side, _)| side)
        };
        assert_eq!(side(false, false), Some(Side::Bottom));
        assert_eq!(side(false, true), Some(Side::Top));
        assert_eq!(side(true, true), Some(Side::Bottom));
    }

    #[test]
    fn a_toggle_that_is_on_looks_it() {
        for skin in SKINS {
            for dark in [false, true] {
                let off = toggle_look(skin, false, palette(dark));
                let on = toggle_look(skin, true, palette(dark));
                assert_ne!(off.rest, on.rest, "{skin:?} {dark}");
                assert_ne!(off.disabled, on.disabled, "{skin:?} {dark}");
                assert_eq!(off.metrics, on.metrics, "{skin:?} {dark}");
                for look in [off, on] {
                    assert_ne!(look.rest, look.pressed, "{skin:?} {dark}");
                    assert!(
                        look.disabled_opacity < 1. || look.disabled != look.rest,
                        "{skin:?} {dark}"
                    );
                }
            }
        }
    }

    #[test]
    fn a_toggle_of_windows_is_its_button() {
        for dark in [false, true] {
            for on in [false, true] {
                assert_eq!(
                    toggle_look(Skin::Windows, on, palette(dark)),
                    look(Skin::Windows, on, palette(dark))
                );
            }
        }
    }

    #[test]
    fn a_toggle_of_gnome_is_darker_while_on() {
        for dark in [false, true] {
            let off = toggle_look(Skin::Adwaita, false, palette(dark));
            assert_eq!(off, look(Skin::Adwaita, false, palette(dark)));
            let on = toggle_look(Skin::Adwaita, true, palette(dark));
            let text = on.rest.foreground;
            assert_eq!(on.rest.background, text.opacity(0.3));
            assert_eq!(on.hover.background, text.opacity(0.35));
            assert_eq!(on.pressed.background, text.opacity(0.4));
        }
    }

    #[test]
    fn a_toggle_of_the_mac_is_tinted_with_the_accent_while_on() {
        for dark in [false, true] {
            let fill = if dark { white } else { black };
            let off = toggle_look(Skin::Mac, false, palette(dark));
            assert_eq!(off.rest.background, fill(0.05));
            assert_eq!(off.pressed.background, fill(0.13));
            assert_eq!(off.disabled.background, fill(0.02));

            let accent = palette(dark).accent;
            let on = toggle_look(Skin::Mac, true, palette(dark));
            assert_eq!(on.rest.background, accent.opacity(0.06));
            assert_eq!(on.rest.foreground, accent);
            assert_eq!(on.pressed.background, accent.opacity(0.16));
            assert_eq!(on.disabled.foreground, accent.opacity(0.4));
        }
    }
}
