//! What a select looks like in each skin: its closed face and its open list. The values
//! and where they come from are in `reference/select.md`: change them together.

use gpui::component::IconName;
use gpui::{BoxShadow, FontWeight, Hsla, point, px, transparent_black};

use crate::Skin;
use crate::glass::inset;
use crate::look::{Look, Palette, argb, black, look, solid, white};

/// The closed face of a select: a standard button with an arrow.
pub(crate) struct TriggerLook {
    pub(crate) face: Look,
    /// The padding before the label and after the arrow.
    pub(crate) padding_left: f32,
    pub(crate) padding_right: f32,
    /// Between the label and the arrow.
    pub(crate) gap: f32,
    pub(crate) min_width: f32,
    pub(crate) arrow: IconName,
    pub(crate) arrow_size: f32,
    /// The arrow's color, when it is not the label's.
    pub(crate) arrow_color: Option<Hsla>,
}

/// Where the list opens.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Placement {
    /// Over the trigger, the chosen option on it.
    Over,
    /// Below the trigger, this far from it.
    Below(f32),
}

/// How the chosen option is marked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Mark {
    CheckBefore,
    CheckAfter,
    /// A short bar of this color at the start of the row, as Windows draws it.
    Pill(Hsla),
}

/// The colors of an option's row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct RowPaint {
    pub(crate) background: Hsla,
    pub(crate) foreground: Hsla,
}

/// The open list.
#[derive(Debug)]
pub(crate) struct MenuLook {
    pub(crate) background: Hsla,
    pub(crate) border: Option<Hsla>,
    pub(crate) radius: f32,
    pub(crate) padding_x: f32,
    pub(crate) padding_y: f32,
    pub(crate) shadows: Vec<BoxShadow>,
    pub(crate) row_height: f32,
    /// Between two rows.
    pub(crate) row_spacing: f32,
    pub(crate) row_radius: f32,
    /// Before what a row holds.
    pub(crate) row_padding: f32,
    /// After it.
    pub(crate) row_padding_end: f32,
    /// Between a check before the label and the label.
    pub(crate) mark_gap: f32,
    pub(crate) text_size: f32,
    pub(crate) text_weight: FontWeight,
    pub(crate) min_width: f32,
    pub(crate) row: RowPaint,
    /// The chosen option while it is not highlighted.
    pub(crate) chosen: RowPaint,
    /// The option under the pointer or the keyboard.
    pub(crate) highlighted: RowPaint,
    /// The same when it is the chosen one.
    pub(crate) chosen_highlighted: RowPaint,
    pub(crate) mark: Mark,
    pub(crate) placement: Placement,
}

pub(crate) fn trigger_look(skin: Skin, palette: Palette) -> TriggerLook {
    let face = look(skin, false, palette);
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => TriggerLook {
            face,
            // The arrow stands in the middle of a square as high as the button.
            padding_left: 12.,
            padding_right: 6.,
            gap: 6.,
            min_width: 0.,
            arrow: IconName::ChevronsUpDown,
            arrow_size: 12.,
            arrow_color: None,
        },
        #[cfg(feature = "windows")]
        Skin::Windows => TriggerLook {
            face,
            padding_left: 11.,
            padding_right: 11.,
            gap: 12.,
            min_width: 64.,
            arrow: IconName::ChevronDown,
            arrow_size: 12.,
            arrow_color: Some(if palette.dark {
                argb(0xc5ff_ffff)
            } else {
                argb(0x9e00_0000)
            }),
        },
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => TriggerLook {
            face,
            padding_left: 10.,
            padding_right: 10.,
            gap: 6.,
            min_width: 0.,
            arrow: IconName::ChevronDown,
            arrow_size: 16.,
            arrow_color: None,
        },
    }
}

pub(crate) fn menu_look(skin: Skin, palette: Palette) -> MenuLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

/// From the bottom of the trigger to the top of the list, which `Popup` calls the offset.
pub(crate) fn menu_offset(menu: &MenuLook, trigger_height: f32, chosen: u16) -> f32 {
    match menu.placement {
        Placement::Below(gap) => gap,
        Placement::Over => {
            let border = if menu.border.is_some() { 1. } else { 0. };
            let rows_above = f32::from(chosen) * (menu.row_height + menu.row_spacing);
            let chosen_center = border + menu.padding_y + rows_above + menu.row_height / 2.;
            -(trigger_height / 2. + chosen_center)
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

fn row(background: Hsla, foreground: Hsla) -> RowPaint {
    RowPaint {
        background,
        foreground,
    }
}

/// The values of Apple's macOS 27 UI kit; of its glass the list has the light inside, and
/// an opaque background in place of the rest (`reference/select.md`).
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> MenuLook {
    let (background, text, ring, glow) = if palette.dark {
        (solid(0x002c_2c2e), white(0.96), black(0.8), white(0.16))
    } else {
        (
            solid(0x00f6_f6f6),
            solid(0x0036_3636),
            black(0.2),
            white(0.06),
        )
    };
    let plain = row(transparent_black(), text);
    MenuLook {
        background,
        border: None,
        radius: 12.,
        padding_x: 5.,
        padding_y: 5.,
        shadows: vec![
            shadow(black(0.3), 4., 24., 0.),
            shadow(ring, 0., 0., 0.5),
            // The light of the glass.
            inset(white(0.05), -4., 8., -4.),
            inset(white(0.05), 4., 8., -4.),
            inset(white(0.15), -0.5, 0., 0.),
            inset(white(0.15), 0.5, 0., 0.),
            inset(glow, 0., 0., 1.),
        ],
        row_height: 24.,
        row_spacing: 0.,
        row_radius: 8.,
        row_padding: 6.,
        row_padding_end: 11.,
        mark_gap: 3.,
        text_size: 13.,
        text_weight: FontWeight::MEDIUM,
        min_width: 80.,
        row: plain,
        chosen: plain,
        highlighted: row(palette.accent, palette.accent_foreground),
        chosen_highlighted: row(palette.accent, palette.accent_foreground),
        mark: Mark::CheckBefore,
        placement: Placement::Over,
    }
}

#[cfg(feature = "windows")]
fn windows(palette: Palette) -> MenuLook {
    // The flyout is acrylic in Windows; these are solid colors in its place.
    let (background, text, border, hover, chosen_hover) = if palette.dark {
        (
            solid(0x002c_2c2c),
            argb(0xffff_ffff),
            argb(0x3300_0000),
            argb(0x0fff_ffff),
            argb(0x0aff_ffff),
        )
    } else {
        (
            solid(0x00f9_f9f9),
            argb(0xe400_0000),
            argb(0x0f00_0000),
            argb(0x0900_0000),
            argb(0x0600_0000),
        )
    };
    // The pill takes the accent shade of an accent button.
    let pill = look(Skin::Windows, true, palette).rest.background;
    MenuLook {
        background,
        border: Some(border),
        radius: 8.,
        padding_x: 5.,
        // The list's margin of 4 and a row's own of 2.
        padding_y: 6.,
        shadows: vec![shadow(black(0.14), 8., 16., 0.)],
        // The padding 5 and 7 around a 19 px line of 14 px text.
        row_height: 31.,
        row_spacing: 4.,
        row_radius: 3.,
        row_padding: 11.,
        row_padding_end: 11.,
        mark_gap: 6.,
        text_size: 14.,
        text_weight: FontWeight::NORMAL,
        min_width: 80.,
        row: row(transparent_black(), text),
        // The chosen row rests in the fill of a hovered one, and takes the lighter
        // fill under the pointer.
        chosen: row(hover, text),
        highlighted: row(hover, text),
        chosen_highlighted: row(chosen_hover, text),
        mark: Mark::Pill(pill),
        placement: Placement::Over,
    }
}

#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> MenuLook {
    let (background, text) = if palette.dark {
        (solid(0x0036_363a), white(1.))
    } else {
        (solid(0x00ff_ffff), argb(0xcc00_0006))
    };
    let plain = row(transparent_black(), text);
    MenuLook {
        background,
        border: None,
        radius: 15.,
        padding_x: 6.,
        padding_y: 6.,
        shadows: vec![
            shadow(black(0.05), 0., 0., 1.),
            shadow(black(0.09), 1., 5., 1.),
            shadow(black(0.05), 2., 14., 3.),
        ],
        row_height: 32.,
        row_spacing: 0.,
        row_radius: 9.,
        row_padding: 12.,
        row_padding_end: 12.,
        mark_gap: 6.,
        text_size: 14.67,
        text_weight: FontWeight::NORMAL,
        min_width: 120.,
        row: plain,
        chosen: plain,
        highlighted: row(text.opacity(0.1), text),
        chosen_highlighted: row(text.opacity(0.1), text),
        mark: Mark::CheckAfter,
        placement: Placement::Below(6.),
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::{Mark, Placement, menu_look, menu_offset, trigger_look};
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
    fn each_system_marks_the_chosen_option_its_way() {
        assert_eq!(menu_look(Skin::Mac, palette(false)).mark, Mark::CheckBefore);
        assert!(matches!(
            menu_look(Skin::Windows, palette(false)).mark,
            Mark::Pill(_)
        ));
        assert_eq!(
            menu_look(Skin::Adwaita, palette(false)).mark,
            Mark::CheckAfter
        );
    }

    #[test]
    fn the_highlighted_option_stands_out() {
        for skin in SKINS {
            for dark in [false, true] {
                let menu = menu_look(skin, palette(dark));
                assert_ne!(menu.highlighted, menu.row, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn only_the_list_of_the_mac_has_light_inside() {
        for dark in [false, true] {
            let lights = SKINS.map(|skin| {
                let menu = menu_look(skin, palette(dark));
                menu.shadows.iter().filter(|shadow| shadow.inset).count()
            });
            assert_eq!(lights, [5, 0, 0]);
        }
    }

    #[test]
    fn gnome_opens_below_the_trigger() {
        let menu = menu_look(Skin::Adwaita, palette(false));
        assert_eq!(menu.placement, Placement::Below(6.));
        assert!((menu_offset(&menu, 34., 2) - 6.).abs() < f32::EPSILON);
    }

    #[test]
    fn macos_and_windows_open_with_the_chosen_option_over_the_trigger() {
        for skin in [Skin::Mac, Skin::Windows] {
            let menu = menu_look(skin, palette(false));
            let height = trigger_look(skin, palette(false)).face.metrics.height;
            let pitch = menu.row_height + menu.row_spacing;
            for chosen in 0..3_u16 {
                // The list's top, from the trigger's top, and the chosen row's center.
                let top = height + menu_offset(&menu, height, chosen);
                let border = if menu.border.is_some() { 1. } else { 0. };
                let center = top
                    + border
                    + menu.padding_y
                    + f32::from(chosen) * pitch
                    + menu.row_height / 2.;
                assert!((center - height / 2.).abs() < 0.01, "{skin:?} {chosen}");
            }
        }
    }
}
