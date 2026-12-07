//! What a dialog and an alert look like in each skin. The values and where they come
//! from are in `reference/dialog.md`: change them together.

use std::time::Duration;

use gpui::base::motion::{Easing, Transition};
#[cfg(feature = "windows")]
use gpui::transparent_black;
use gpui::{BoxShadow, FontWeight, Hsla, point, px};

use crate::Skin;
use crate::button::Shape;
#[cfg(feature = "macos")]
use crate::glass::inset;
#[cfg(feature = "windows")]
use crate::look::argb;
use crate::look::{Palette, black};
#[cfg(any(feature = "macos", feature = "adwaita"))]
use crate::look::{solid, white};

/// How the buttons below the content are laid out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Row {
    /// Each as wide as its label, at the end of the row.
    End,
    /// Equal columns across the dialog; one button alone takes the right half.
    Halves,
    /// Equal columns, which go one above the other, the first one lowest, when their
    /// labels don't fit side by side.
    Columns,
}

/// The part of the dialog that holds the buttons.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct FooterLook {
    pub(crate) top: f32,
    pub(crate) x: f32,
    pub(crate) bottom: f32,
    pub(crate) gap: f32,
    pub(crate) row: Row,
}

/// The button that closes a dialog, at its top right corner.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct CloseLook {
    /// Whether the system draws one unless the application says otherwise.
    pub(crate) by_default: bool,
    pub(crate) size: f32,
    pub(crate) radius: f32,
    pub(crate) top: f32,
    pub(crate) right: f32,
    pub(crate) background: Hsla,
    pub(crate) hover: Hsla,
    pub(crate) pressed: Hsla,
    pub(crate) icon_size: f32,
}

/// Everything needed to draw one dialog.
#[derive(Clone)]
pub(crate) struct DialogLook {
    /// What covers the window behind the dialog.
    pub(crate) overlay: Hsla,
    pub(crate) background: Hsla,
    pub(crate) foreground: Hsla,
    pub(crate) border: Option<Hsla>,
    pub(crate) radius: f32,
    pub(crate) shadows: Vec<BoxShadow>,
    pub(crate) min_width: f32,
    pub(crate) max_width: f32,
    pub(crate) min_height: f32,
    /// The height of a bar that holds the title and the close button, as GNOME has.
    pub(crate) header: Option<f32>,
    /// A layer of its own behind the content, and the line under it, as Windows has.
    pub(crate) layer: Option<(Hsla, Hsla)>,
    /// Around the content.
    pub(crate) padding_top: f32,
    pub(crate) padding_x: f32,
    pub(crate) padding_bottom: f32,
    /// Between the icon, the title, the description and what follows.
    pub(crate) gap: f32,
    pub(crate) title_size: f32,
    pub(crate) title_weight: FontWeight,
    pub(crate) text_size: f32,
    /// The height of a line, in text sizes.
    pub(crate) line_height: f32,
    /// Whether the icon, the title and the description are centered.
    pub(crate) centered: bool,
    pub(crate) footer: FooterLook,
    /// The size of an alert's own buttons, when they differ from other buttons.
    pub(crate) button: Option<Shape>,
    /// Whether the button of the main action comes before Cancel.
    pub(crate) ok_first: bool,
    pub(crate) close: CloseLook,
    /// How the dialog appears.
    pub(crate) motion: Transition,
}

/// The look of an `alert` or of a plain dialog of `skin`.
pub(crate) fn dialog_look(skin: Skin, alert: bool, palette: Palette) -> DialogLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => {
            if alert {
                mac_alert(palette)
            } else {
                mac(palette)
            }
        }
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => {
            if alert {
                adwaita_alert(palette)
            } else {
                adwaita(palette)
            }
        }
    }
}

fn shadow(color: Hsla, y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    }
}

fn motion(millis: u64, easing: Easing) -> Transition {
    Transition::new(Duration::from_millis(millis)).easing(easing)
}

/// The "Dialogs" page of Apple's macOS 27 UI kit.
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> DialogLook {
    let (overlay, background, text, border, shadows) = if palette.dark {
        (
            solid(0x0017_1717).opacity(0.62),
            solid(0x001e_1e1e),
            white(1.),
            Some(white(0.2)),
            vec![
                shadow(black(0.4), 16., 33., 0.),
                shadow(black(0.8), 0., 1., 0.),
            ],
        )
    } else {
        (
            solid(0x00ab_abab).opacity(0.6),
            white(1.),
            black(0.85),
            None,
            vec![
                shadow(black(0.4), 36., 100., 0.),
                shadow(black(0.8), 0., 1., 0.),
            ],
        )
    };
    DialogLook {
        overlay,
        background,
        foreground: text,
        border,
        radius: 26.,
        shadows,
        min_width: 390.,
        max_width: 390.,
        min_height: 0.,
        header: None,
        layer: None,
        padding_top: 20.,
        padding_x: 20.,
        padding_bottom: 20.,
        gap: 6.,
        title_size: 14.,
        title_weight: FontWeight::BOLD,
        text_size: 13.,
        line_height: 16. / 13.,
        centered: false,
        footer: FooterLook {
            top: 0.,
            x: 20.,
            bottom: 20.,
            gap: 8.,
            row: Row::End,
        },
        button: None,
        ok_first: false,
        close: CloseLook {
            by_default: false,
            size: 20.,
            radius: 10.,
            top: 12.,
            right: 12.,
            background: text.opacity(0.07),
            hover: text.opacity(0.07),
            pressed: text.opacity(0.16),
            icon_size: 12.,
        },
        // An estimate: the kit shows no motion.
        motion: motion(200, Easing::EaseOut),
    }
}

/// The "Alerts" page of Apple's macOS 27 UI kit. Of its glass the alert has the light
/// inside, and an opaque background in place of the rest.
#[cfg(feature = "macos")]
fn mac_alert(palette: Palette) -> DialogLook {
    let (background, text, shadows) = if palette.dark {
        (
            solid(0x0026_2626),
            white(1.),
            vec![
                shadow(black(0.45), 18., 48., 0.),
                shadow(black(0.8), 0., 0., 0.5),
                inset(white(0.2), 2., 0.2, -1.2),
            ],
        )
    } else {
        (
            solid(0x00f6_f6f6),
            black(0.85),
            vec![
                shadow(black(0.25), 18., 46., 0.),
                shadow(black(0.1), 0., 0., 0.5),
                inset(white(1.), 2., 0.25, -1.5),
            ],
        )
    };
    DialogLook {
        background,
        foreground: text,
        border: None,
        shadows,
        min_width: 260.,
        max_width: 260.,
        // The text starts 6 px inside the buttons.
        padding_x: 22.,
        padding_bottom: 16.,
        gap: 10.,
        title_size: 13.,
        footer: FooterLook {
            top: 0.,
            x: 16.,
            bottom: 16.,
            gap: 8.,
            row: Row::Columns,
        },
        button: Some(Shape {
            height: 28.,
            radius: 14.,
            padding: 16.,
        }),
        ..mac(palette)
    }
}

/// `WinUI`'s `ContentDialog`, which is the alert too.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> DialogLook {
    let (background, text, layer, line, subtle, subtle_pressed) = if palette.dark {
        (
            argb(0xff20_2020),
            argb(0xffff_ffff),
            argb(0x0dff_ffff),
            argb(0x1900_0000),
            argb(0x0fff_ffff),
            argb(0x0aff_ffff),
        )
    } else {
        (
            argb(0xfff3_f3f3),
            argb(0xe400_0000),
            argb(0xffff_ffff),
            argb(0x0f00_0000),
            argb(0x0900_0000),
            argb(0x0600_0000),
        )
    };
    DialogLook {
        overlay: argb(0x4d00_0000),
        background,
        foreground: text,
        border: Some(argb(0x6675_7575)),
        radius: 8.,
        // An estimate of the shadow Windows casts from a dialog's elevation.
        shadows: vec![
            shadow(black(0.19), 32., 64., 0.),
            shadow(black(0.15), 2., 21., 0.),
        ],
        min_width: 320.,
        max_width: 548.,
        min_height: 184.,
        header: None,
        layer: Some((layer, line)),
        padding_top: 24.,
        padding_x: 24.,
        padding_bottom: 24.,
        gap: 12.,
        title_size: 20.,
        title_weight: FontWeight::SEMIBOLD,
        text_size: 14.,
        line_height: 19. / 14.,
        centered: false,
        footer: FooterLook {
            top: 24.,
            x: 24.,
            bottom: 24.,
            gap: 8.,
            row: Row::Halves,
        },
        button: None,
        ok_first: true,
        close: CloseLook {
            by_default: false,
            size: 32.,
            radius: 4.,
            top: 8.,
            right: 8.,
            background: transparent_black(),
            hover: subtle,
            pressed: subtle_pressed,
            icon_size: 12.,
        },
        // The fade of `ContentDialog`, which also shrinks it into place.
        motion: motion(83, Easing::Linear),
    }
}

/// libadwaita's `AdwDialog`: a sheet in the window's colors with a header bar.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> DialogLook {
    // `--shade-color`, twice as strong.
    let ink = solid(0x0000_0006);
    let (overlay, background, text) = if palette.dark {
        (ink.opacity(0.5), solid(0x0022_2226), white(1.))
    } else {
        (ink.opacity(0.14), solid(0x00fa_fafb), ink.opacity(0.8))
    };
    DialogLook {
        overlay,
        background,
        foreground: text,
        border: Some(white(0.07)),
        radius: 15.,
        shadows: vec![
            shadow(ink.opacity(0.03), 0., 14., 2.),
            shadow(ink.opacity(0.1), 0., 5., 2.),
            shadow(black(0.05), 0., 0., 1.),
        ],
        // Estimates: an `AdwDialog` takes the size of what it holds.
        min_width: 360.,
        max_width: 600.,
        min_height: 0.,
        header: Some(47.),
        layer: None,
        padding_top: 6.,
        padding_x: 24.,
        padding_bottom: 24.,
        gap: 12.,
        // 11 pt, GNOME's default.
        title_size: 14.67,
        title_weight: FontWeight::BOLD,
        text_size: 14.67,
        line_height: 1.36,
        centered: false,
        footer: FooterLook {
            top: 0.,
            x: 24.,
            bottom: 24.,
            gap: 12.,
            row: Row::Columns,
        },
        button: None,
        ok_first: false,
        close: CloseLook {
            by_default: true,
            size: 24.,
            radius: 12.,
            top: 11.5,
            right: 11.,
            background: text.opacity(0.1),
            hover: text.opacity(0.15),
            pressed: text.opacity(0.3),
            icon_size: 16.,
        },
        // The sheet's spring, until it first reaches its place.
        motion: motion(130, Easing::EaseInOut),
    }
}

/// libadwaita's `AdwAlertDialog`.
#[cfg(feature = "adwaita")]
fn adwaita_alert(palette: Palette) -> DialogLook {
    let plain = adwaita(palette);
    let background = if palette.dark {
        solid(0x0036_363a)
    } else {
        plain.background
    };
    DialogLook {
        background,
        radius: 18.,
        min_width: 300.,
        max_width: 372.,
        header: None,
        padding_top: 32.,
        padding_bottom: 9.,
        gap: 10.,
        // `.title-2`.
        title_size: 14.67 * 1.36,
        title_weight: FontWeight::EXTRA_BOLD,
        centered: true,
        footer: FooterLook {
            top: 12.,
            ..plain.footer
        },
        button: Some(Shape {
            height: 44.,
            radius: 12.,
            padding: 20.,
        }),
        close: CloseLook {
            by_default: false,
            ..plain.close
        },
        ..plain
    }
}
