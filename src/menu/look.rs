//! What an open menu looks like in each skin: the list of a select, and a menu of
//! commands. The values and where they come from are in `reference/select.md` and
//! `reference/menu.md`: change them together.

use gpui::{BoxShadow, FontWeight, Hsla, point, px, transparent_black};

use crate::Skin;
#[cfg(feature = "macos")]
use crate::glass::inset;
#[cfg(feature = "windows")]
use crate::look::look;
use crate::look::{Palette, argb, black, solid, white};

/// How the chosen option is marked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Mark {
    /// No option is chosen: a menu of commands.
    None,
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

/// The line between two groups of commands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SeparatorLook {
    pub(crate) color: Hsla,
    /// From the panel's padding to the ends of the line; negative reaches into it.
    pub(crate) margin_x: f32,
    pub(crate) margin_y: f32,
}

/// An open menu: a list of options, or of commands.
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
    /// Above and below each row of a command.
    pub(crate) row_margin: f32,
    /// The label of a command that can't be chosen.
    pub(crate) disabled: Hsla,
    pub(crate) separator: SeparatorLook,
    /// The keys written after a command's label.
    pub(crate) shortcut: Hsla,
    pub(crate) shortcut_size: f32,
    /// Between a label and its keys.
    pub(crate) shortcut_gap: f32,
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

/// The menu of commands of `skin`: the list's panel, with rows for commands.
pub(crate) fn commands_look(skin: Skin, palette: Palette) -> MenuLook {
    let menu = menu_look(skin, palette);
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac_commands(menu, palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows_commands(menu, palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita_commands(menu),
    }
}

/// The page "Menus" of Apple's macOS 27 UI kit, without a column for a check.
#[cfg(feature = "macos")]
fn mac_commands(menu: MenuLook, palette: Palette) -> MenuLook {
    let (disabled, line) = if palette.dark {
        (white(0.3), white(0.08))
    } else {
        (black(0.3), black(0.07))
    };
    MenuLook {
        mark: Mark::None,
        row_padding: 11.,
        row_padding_end: 11.,
        disabled,
        separator: SeparatorLook {
            color: line,
            margin_x: 11.,
            margin_y: 5.,
        },
        shortcut: disabled,
        shortcut_size: menu.text_size,
        ..menu
    }
}

/// The values of `WinUI`'s `MenuFlyout`, with the padding it takes for a mouse.
#[cfg(feature = "windows")]
fn windows_commands(menu: MenuLook, palette: Palette) -> MenuLook {
    let (disabled, line, shortcut) = if palette.dark {
        (argb(0x5dff_ffff), argb(0x15ff_ffff), argb(0xc5ff_ffff))
    } else {
        (argb(0x5c00_0000), argb(0x0f00_0000), argb(0x9e00_0000))
    };
    MenuLook {
        mark: Mark::None,
        padding_x: 4.,
        padding_y: 2.,
        // The padding 4 and 5 around a 19 px line of 14 px text.
        row_height: 28.,
        row_spacing: 0.,
        row_margin: 2.,
        row_radius: 4.,
        min_width: 96.,
        disabled,
        separator: SeparatorLook {
            color: line,
            // From edge to edge of the panel.
            margin_x: -4.,
            margin_y: 1.,
        },
        shortcut,
        ..menu
    }
}

/// The values of libadwaita's popover menu.
#[cfg(feature = "adwaita")]
fn adwaita_commands(menu: MenuLook) -> MenuLook {
    let text = menu.row.foreground;
    MenuLook {
        mark: Mark::None,
        disabled: text.opacity(0.5),
        separator: SeparatorLook {
            color: text.opacity(0.15),
            margin_x: 0.,
            margin_y: 6.,
        },
        shortcut: text.opacity(0.55),
        shortcut_size: menu.text_size,
        ..menu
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
        row_margin: 0.,
        disabled: transparent_black(),
        separator: SeparatorLook {
            color: transparent_black(),
            margin_x: 0.,
            margin_y: 0.,
        },
        shortcut: transparent_black(),
        shortcut_size: 12.,
        shortcut_gap: 24.,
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
        row_margin: 0.,
        disabled: transparent_black(),
        separator: SeparatorLook {
            color: transparent_black(),
            margin_x: 0.,
            margin_y: 0.,
        },
        shortcut: transparent_black(),
        shortcut_size: 12.,
        shortcut_gap: 24.,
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
        row_margin: 0.,
        disabled: transparent_black(),
        separator: SeparatorLook {
            color: transparent_black(),
            margin_x: 0.,
            margin_y: 0.,
        },
        shortcut: transparent_black(),
        shortcut_size: 12.,
        shortcut_gap: 24.,
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::{Mark, commands_look, menu_look};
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
    fn a_menu_of_commands_keeps_the_panel_of_the_list() {
        for skin in SKINS {
            for dark in [false, true] {
                let list = menu_look(skin, palette(dark));
                let commands = commands_look(skin, palette(dark));
                assert_eq!(commands.background, list.background, "{skin:?} {dark}");
                assert_eq!(commands.radius, list.radius, "{skin:?} {dark}");
                assert_eq!(commands.shadows, list.shadows, "{skin:?} {dark}");
                assert_eq!(commands.mark, Mark::None, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn a_command_that_cant_be_chosen_is_fainter() {
        for skin in SKINS {
            for dark in [false, true] {
                let menu = commands_look(skin, palette(dark));
                assert!(menu.disabled.a < menu.row.foreground.a, "{skin:?} {dark}");
                assert!(menu.separator.color.a > 0., "{skin:?} {dark}");
            }
        }
    }
}
