//! What the button of a combobox looks like in each skin, and its list. The values and
//! where they come from are in `reference/combobox.md`: change them together.

use gpui::{Hsla, transparent_black};

use crate::Skin;
use crate::look::Palette;
#[cfg(feature = "windows")]
use crate::look::argb;
#[cfg(feature = "macos")]
use crate::look::{black, white};
#[cfg(any(feature = "macos", feature = "adwaita"))]
use crate::menu::look::Mark;
use crate::menu::look::{MenuLook, menu_look};

// The glyphs, drawn on a grid of their size. GPUI takes only their shape.

/// macOS, 10 px.
#[cfg(feature = "macos")]
const MAC_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10">
<path d="M2 3.5 5 6.5 8 3.5" fill="none" stroke="currentColor" stroke-width="1.5"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
/// Windows, 12 px.
#[cfg(feature = "windows")]
const WINDOWS_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 12 12">
<path d="M2 4 6 8 10 4" fill="none" stroke="currentColor" stroke-width="1"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;
/// GNOME, 16 px.
#[cfg(feature = "adwaita")]
const ADWAITA_DOWN: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 16 16">
<path d="M4 6 8 10 12 6" fill="none" stroke="currentColor" stroke-width="2"
stroke-linecap="round" stroke-linejoin="round"/></svg>"#;

/// The colors of the button in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ButtonPaint {
    pub(crate) fill: Hsla,
    pub(crate) glyph: Hsla,
}

/// Everything needed to draw what a combobox adds to its field.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ComboboxLook {
    /// Of the button in the field's end.
    pub(crate) width: f32,
    pub(crate) height: f32,
    /// Between the text and the button.
    pub(crate) gap: f32,
    /// Between the button and the field's end.
    pub(crate) end: f32,
    pub(crate) radius: f32,
    /// A line before a button that is the field's end: such a button is round only
    /// where the field is.
    pub(crate) line: Option<Hsla>,
    pub(crate) glyph: &'static [u8],
    pub(crate) glyph_size: f32,
    /// Moves the glyph this far toward the text from the button's middle, twice over.
    pub(crate) glyph_nudge: f32,
    pub(crate) rest: ButtonPaint,
    pub(crate) hover: ButtonPaint,
    pub(crate) pressed: ButtonPaint,
    pub(crate) disabled: ButtonPaint,
    /// From the field to its list.
    pub(crate) list_gap: f32,
    /// The most that the options take before they scroll.
    pub(crate) list_height: f32,
}

/// The look of a combobox of `skin`.
pub(crate) fn combobox_look(skin: Skin, palette: Palette) -> ComboboxLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

/// The list of a combobox of `skin`: the menu's, without a column for a check, since
/// neither the Mac nor GNOME puts one in the list of a field. Windows keeps its pill.
pub(crate) fn list_look(skin: Skin, palette: Palette) -> MenuLook {
    let menu = menu_look(skin, palette);
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => MenuLook {
            mark: Mark::None,
            row_padding: 11.,
            ..menu
        },
        #[cfg(feature = "windows")]
        Skin::Windows => menu,
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => MenuLook {
            mark: Mark::None,
            ..menu
        },
    }
}

/// The page "Combo Boxes" of Apple's macOS 27 UI kit, regular size.
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> ComboboxLook {
    let (ink, rest_share, glyph): (fn(f32) -> Hsla, _, _) = if palette.dark {
        (white, 0.07, gpui::white())
    } else {
        (black, 0.08, black(0.85))
    };
    let rest = ButtonPaint {
        fill: ink(rest_share),
        glyph,
    };
    ComboboxLook {
        width: 24.,
        height: 20.,
        gap: 2.,
        end: 2.,
        radius: 4.5,
        line: None,
        glyph: MAC_DOWN,
        glyph_size: 10.,
        glyph_nudge: 0.,
        rest,
        hover: rest,
        pressed: ButtonPaint {
            fill: ink(0.16),
            glyph,
        },
        disabled: ButtonPaint {
            fill: ink(0.04),
            glyph: ink(0.25),
        },
        // The kit shows no open list: an estimate, as are its five rows.
        list_gap: 4.,
        list_height: 120.,
    }
}

/// `WinUI`'s editable `ComboBox`.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> ComboboxLook {
    let [hover, pressed, glyph, disabled_glyph] = if palette.dark {
        [
            argb(0x0fff_ffff),
            argb(0x0aff_ffff),
            argb(0xc5ff_ffff),
            argb(0x5dff_ffff),
        ]
    } else {
        [
            argb(0x0900_0000),
            argb(0x0600_0000),
            argb(0x9e00_0000),
            argb(0x5c00_0000),
        ]
    };
    let paint = |fill, glyph| ButtonPaint { fill, glyph };
    ComboboxLook {
        width: 30.,
        // The field's 32 px less the margins.
        height: 24.,
        gap: 4.,
        end: 4.,
        radius: 4.,
        line: None,
        glyph: WINDOWS_DOWN,
        glyph_size: 12.,
        // The glyph ends 14 px from the field's edge.
        glyph_nudge: 2.,
        rest: paint(transparent_black(), glyph),
        hover: paint(hover, glyph),
        pressed: paint(pressed, glyph),
        disabled: paint(transparent_black(), disabled_glyph),
        list_gap: 0.,
        // `MaxDropDownHeight` of 504, less the list's margins.
        list_height: 492.,
    }
}

/// libadwaita's entry and the button of a `GtkComboBox`, linked.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> ComboboxLook {
    let button = crate::look::look(Skin::Adwaita, false, palette);
    let text = button.rest.foreground;
    // Over the field's own fill of 10%, to come to a button's 15% and 30%.
    let paint = |share: f32| ButtonPaint {
        fill: text.opacity(share),
        glyph: text,
    };
    ComboboxLook {
        // A 16 px arrow and the padding of a button, 10 px each side.
        width: 36.,
        height: button.metrics.height,
        gap: 9.,
        end: 0.,
        radius: button.metrics.radius,
        line: Some(text.opacity(0.1)),
        glyph: ADWAITA_DOWN,
        glyph_size: 16.,
        glyph_nudge: 0.,
        rest: paint(0.),
        hover: paint(0.055),
        pressed: paint(0.22),
        disabled: ButtonPaint {
            fill: transparent_black(),
            glyph: text.opacity(button.disabled_opacity),
        },
        list_gap: 6.,
        // `GtkDropDown`'s.
        list_height: 400.,
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::{combobox_look, list_look};
    use crate::Skin;
    use crate::look::Palette;
    use crate::menu::look::{Mark, menu_look};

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
    fn each_skin_has_its_own_button_and_height_of_list() {
        let sizes = SKINS.map(|skin| {
            let look = combobox_look(skin, palette(false));
            (look.width, look.height, look.list_height)
        });
        assert_eq!(
            sizes,
            [(24., 20., 120.), (30., 24., 492.), (36., 34., 400.)]
        );
    }

    #[test]
    fn only_gnome_parts_the_button_from_the_text_with_a_line() {
        let lines = SKINS.map(|skin| combobox_look(skin, palette(false)).line.is_some());
        assert_eq!(lines, [false, false, true]);
    }

    #[test]
    fn the_button_changes_when_pressed_and_fades_when_disabled() {
        for skin in SKINS {
            for dark in [false, true] {
                let look = combobox_look(skin, palette(dark));
                assert_ne!(look.pressed.fill, look.rest.fill, "{skin:?} {dark}");
                assert!(look.disabled.glyph.a < look.rest.glyph.a, "{skin:?} {dark}");
            }
        }
    }

    #[test]
    fn the_list_has_the_menus_panel_and_only_windows_marks_the_chosen() {
        for skin in SKINS {
            let menu = menu_look(skin, palette(false));
            let list = list_look(skin, palette(false));
            assert_eq!(list.background, menu.background, "{skin:?}");
            assert_eq!(list.row_height, menu.row_height, "{skin:?}");
            let marked = matches!(list.mark, Mark::Pill(_));
            assert_eq!(marked, skin == Skin::Windows, "{skin:?}");
            assert!(marked || list.mark == Mark::None, "{skin:?}");
        }
    }
}
