//! What a group and its rows look like in each skin. The values and where they come
//! from are in `reference/group-box.md`: change them together.

use gpui::{BoxShadow, FontWeight, Hsla, transparent_black};
#[cfg(feature = "adwaita")]
use gpui::{point, px};

use crate::Skin;
#[cfg(any(feature = "windows", feature = "adwaita"))]
use crate::look::argb;
#[cfg(feature = "adwaita")]
use crate::look::standalone;
use crate::look::{FocusRing, Palette, look};
#[cfg(feature = "macos")]
use crate::look::{black, white};

/// One line of text.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct TextLook {
    pub(super) size: f32,
    pub(super) line: f32,
    pub(super) weight: FontWeight,
}

/// The colors of a row, or of a card, in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Face {
    pub(super) background: Hsla,
    pub(super) border: Hsla,
    pub(super) title: Hsla,
    pub(super) description: Hsla,
    /// The icon at the start and the chevron at the end.
    pub(super) icon: Hsla,
    pub(super) chevron: Hsla,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct RowLook {
    pub(super) min_height: f32,
    pub(super) padding_x: f32,
    /// Above and below the whole row.
    pub(super) padding_y: f32,
    /// Above and below the title and the description, besides.
    pub(super) text_margin: f32,
    /// Between the title and the description.
    pub(super) text_gap: f32,
    /// Above and below content that is not a row.
    pub(super) content_padding: f32,
    pub(super) title: TextLook,
    pub(super) description: TextLook,
    pub(super) icon_size: f32,
    /// The room the icon is in the middle of.
    pub(super) icon_box: f32,
    pub(super) icon_start: f32,
    pub(super) icon_end: f32,
    /// Between the text and what follows it.
    pub(super) text_end: f32,
    /// Between two controls.
    pub(super) control_gap: f32,
    pub(super) chevron_size: f32,
    pub(super) chevron_gap: f32,
    pub(super) rest: Face,
    pub(super) hover: Face,
    pub(super) pressed: Face,
    pub(super) disabled: Face,
    pub(super) focus: FocusRing,
}

/// The title and description above the group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct HeaderLook {
    pub(super) title: TextLook,
    pub(super) title_color: Hsla,
    pub(super) description: TextLook,
    pub(super) description_color: Hsla,
    /// From the group's start to the text's.
    pub(super) inset: f32,
    pub(super) gap: f32,
    /// To the group, under a description and under a title alone.
    pub(super) space: f32,
    pub(super) space_alone: f32,
    /// The least height of a title alone.
    pub(super) height_alone: f32,
}

#[derive(Debug, Clone)]
pub(super) struct GroupLook {
    /// Each item is a card of its own, and there is no box around them.
    pub(super) separate: bool,
    /// Of the box. A card of its own takes the colors of the row's state.
    pub(super) background: Hsla,
    pub(super) radius: f32,
    pub(super) shadows: Vec<BoxShadow>,
    /// Between two cards.
    pub(super) spacing: f32,
    /// The color of the line between two items and how far it stops short of the sides.
    pub(super) separator: Option<(Hsla, f32)>,
    pub(super) header: HeaderLook,
    pub(super) row: RowLook,
}

impl GroupLook {
    /// Gives every text the size GNOME is set to, `body`, in proportion.
    pub(super) fn set_text_size(&mut self, body: f32) {
        let scale = body / self.row.title.size;
        for text in [
            &mut self.row.title,
            &mut self.row.description,
            &mut self.header.title,
            &mut self.header.description,
        ] {
            text.size *= scale;
            text.line *= scale;
        }
    }
}

pub(super) fn group_look(skin: Skin, palette: Palette) -> GroupLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

fn text(size: f32, line: f32, weight: FontWeight) -> TextLook {
    TextLook { size, line, weight }
}

/// The grouped form of macOS.
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> GroupLook {
    let ink = if palette.dark { white } else { black };
    let secondary = ink(if palette.dark { 0.55 } else { 0.5 });
    let rest = Face {
        background: transparent_black(),
        border: transparent_black(),
        title: ink(0.85),
        description: secondary,
        icon: ink(0.55),
        chevron: ink(0.5),
    };
    let faint = ink(0.25);
    let focus = look(Skin::Mac, false, palette).focus;
    GroupLook {
        separate: false,
        background: ink(0.03),
        radius: 12.,
        shadows: Vec::new(),
        spacing: 0.,
        separator: Some((ink(0.05), 10.)),
        header: HeaderLook {
            title: text(13., 16., FontWeight::BOLD),
            title_color: ink(0.85),
            description: text(11., 14., FontWeight::MEDIUM),
            description_color: secondary,
            inset: 10.,
            gap: 2.,
            space: 8.,
            space_alone: 8.,
            height_alone: 0.,
        },
        row: RowLook {
            min_height: 40.,
            padding_x: 10.,
            padding_y: 12.,
            text_margin: 0.,
            text_gap: 2.,
            content_padding: 12.,
            title: text(13., 16., FontWeight::MEDIUM),
            description: text(11., 14., FontWeight::MEDIUM),
            icon_size: 16.,
            icon_box: 20.,
            icon_start: 0.,
            icon_end: 10.,
            text_end: 12.,
            control_gap: 8.,
            chevron_size: 12.,
            chevron_gap: 8.,
            rest,
            hover: Face {
                background: ink(0.05),
                ..rest
            },
            pressed: Face {
                background: ink(0.1),
                ..rest
            },
            disabled: Face {
                title: faint,
                description: faint,
                icon: faint,
                chevron: faint,
                ..rest
            },
            // Inside the row.
            focus: FocusRing {
                offset: -focus.width,
                inner: None,
                ..focus
            },
        },
    }
}

/// `CardBackgroundFillColorDefault`, `CardStrokeColorDefault`, `TextFillColor` Primary,
/// Secondary and Disabled, `ControlFillColor` Secondary, Tertiary and Disabled, and
/// `ControlStrokeColorDefault`.
#[cfg(feature = "windows")]
fn windows_colors(dark: bool) -> [Hsla; 9] {
    let colors = if dark {
        [
            0x0dff_ffff,
            0x1900_0000,
            0xffff_ffff,
            0xc5ff_ffff,
            0x5dff_ffff,
            0x15ff_ffff,
            0x08ff_ffff,
            0x0bff_ffff,
            0x12ff_ffff,
        ]
    } else {
        [
            0xb3ff_ffff,
            0x0f00_0000,
            0xe400_0000,
            0x9e00_0000,
            0x5c00_0000,
            0x80f9_f9f9,
            0x4df9_f9f9,
            0x4df9_f9f9,
            0x0f00_0000,
        ]
    };
    colors.map(argb)
}

/// The Windows Community Toolkit's `SettingsCard`, as in the Settings of Windows 11.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> GroupLook {
    let [
        card,
        stroke,
        primary,
        secondary,
        disabled,
        over,
        down,
        off,
        control_stroke,
    ] = windows_colors(palette.dark);
    let rest = Face {
        background: card,
        border: stroke,
        title: primary,
        description: secondary,
        icon: primary,
        chevron: primary,
    };
    GroupLook {
        separate: true,
        background: transparent_black(),
        // `ControlCornerRadius`.
        radius: 4.,
        shadows: Vec::new(),
        spacing: 4.,
        separator: None,
        header: HeaderLook {
            // `BodyStrongTextBlockStyle`.
            title: text(14., 20., FontWeight::SEMIBOLD),
            title_color: primary,
            description: text(12., 16., FontWeight::NORMAL),
            description_color: secondary,
            inset: 1.,
            gap: 2.,
            space: 6.,
            space_alone: 6.,
            height_alone: 0.,
        },
        row: RowLook {
            // `SettingsCardMinHeight` and `SettingsCardPadding`, inside a border of 1.
            min_height: 68.,
            padding_x: 16.,
            padding_y: 16.,
            text_margin: 0.,
            text_gap: 0.,
            content_padding: 16.,
            title: text(14., 20., FontWeight::NORMAL),
            description: text(12., 16., FontWeight::NORMAL),
            icon_size: 20.,
            icon_box: 20.,
            icon_start: 2.,
            icon_end: 20.,
            text_end: 24.,
            control_gap: 8.,
            chevron_size: 13.,
            chevron_gap: 14.,
            rest,
            hover: Face {
                background: over,
                border: control_stroke,
                ..rest
            },
            pressed: Face {
                background: down,
                border: control_stroke,
                title: secondary,
                icon: secondary,
                chevron: secondary,
                ..rest
            },
            disabled: Face {
                background: off,
                border: control_stroke,
                title: disabled,
                description: disabled,
                icon: disabled,
                chevron: disabled,
            },
            focus: look(Skin::Windows, false, palette).focus,
        },
    }
}

/// libadwaita's `AdwPreferencesGroup` with `AdwActionRow`s.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> GroupLook {
    let Palette { dark, accent, .. } = palette;
    // `--card-fg-color`, `--card-bg-color` and `--card-shade-color`.
    let (ink, card, shade) = if dark {
        (gpui::white(), argb(0x14ff_ffff), argb(0x5c00_0006))
    } else {
        (argb(0xcc00_0006), gpui::white(), argb(0x1200_0006))
    };
    // `--dim-opacity`.
    let dim = ink.opacity(0.55);
    let rest = Face {
        background: transparent_black(),
        border: transparent_black(),
        title: ink,
        description: dim,
        icon: ink,
        chevron: ink,
    };
    // `--disabled-opacity`.
    let faint = ink.opacity(0.5);
    let shadow = |y, blur, spread, alpha| BoxShadow {
        color: argb(0xff00_0006).opacity(alpha),
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: false,
    };
    // 11 pt, GNOME's default.
    let body = 14.67;
    GroupLook {
        separate: false,
        background: card,
        // `$card_radius`.
        radius: 12.,
        shadows: vec![
            shadow(0., 0., 1., 0.03),
            shadow(1., 3., 1., 0.07),
            shadow(2., 6., 2., 0.03),
        ],
        spacing: 0.,
        separator: Some((shade, 0.)),
        header: HeaderLook {
            title: text(body, 20., FontWeight::BOLD),
            title_color: ink,
            description: text(body, 20., FontWeight::NORMAL),
            description_color: dim,
            inset: 0.,
            gap: 6.,
            // The header's margin and the box's spacing.
            space: 12.,
            space_alone: 6.,
            height_alone: 34.,
        },
        row: RowLook {
            // 50 px, and the row's padding of 2.
            min_height: 54.,
            padding_x: 14.,
            padding_y: 2.,
            text_margin: 6.,
            text_gap: 3.,
            content_padding: 14.,
            title: text(body, 20., FontWeight::NORMAL),
            // `font-size: smaller`.
            description: text(body / 1.2, 17., FontWeight::NORMAL),
            icon_size: 16.,
            icon_box: 16.,
            icon_start: 0.,
            icon_end: 12.,
            text_end: 6.,
            control_gap: 6.,
            chevron_size: 16.,
            chevron_gap: 6.,
            rest,
            hover: Face {
                background: ink.opacity(0.03),
                ..rest
            },
            pressed: Face {
                background: ink.opacity(0.08),
                ..rest
            },
            disabled: Face {
                title: faint,
                description: dim.opacity(0.5),
                icon: faint,
                chevron: faint,
                ..rest
            },
            // Half inside the row.
            focus: FocusRing {
                color: standalone(accent, dark).opacity(0.5),
                width: 2.,
                offset: -1.,
                inner: None,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use gpui::{px, rgb};

    use super::group_look;
    use crate::Skin;
    use crate::look::Palette;

    fn palette(dark: bool) -> Palette {
        Palette {
            dark,
            accent: rgb(0x0035_84e4).into(),
            accent_foreground: gpui::white(),
            background: gpui::white(),
        }
    }

    #[test]
    fn each_system_has_its_group() {
        for dark in [false, true] {
            let look = |skin| group_look(skin, palette(dark));
            let (mac, windows, gnome) = (look(Skin::Mac), look(Skin::Windows), look(Skin::Adwaita));
            assert_eq!(
                [mac.separate, windows.separate, gnome.separate],
                [false, true, false],
                "{dark}"
            );
            assert_eq!([mac.radius, windows.radius, gnome.radius], [12., 4., 12.]);
            assert!(mac.separator.is_some() && gnome.separator.is_some());
            assert!(windows.separator.is_none());
            assert!(mac.shadows.is_empty() && windows.shadows.is_empty());
            assert_eq!(gnome.shadows.last().map(|s| s.blur_radius), Some(px(6.)));
            assert_eq!(mac.row.rest.title.l > 0.5, dark);
            assert_eq!(windows.row.rest.title.l > 0.5, dark);
        }
    }

    #[test]
    fn gnomes_text_size_scales_every_text() {
        let mut look = group_look(Skin::Adwaita, palette(false));
        let before = look.row.description.size / look.row.title.size;
        look.set_text_size(20.);
        assert!((look.row.title.size - 20.).abs() < 0.01);
        assert!((look.header.title.size - 20.).abs() < 0.01);
        assert!((look.row.description.size / look.row.title.size - before).abs() < 0.001);
    }
}
