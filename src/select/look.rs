//! What a select looks like in each skin: its closed face, and where its list opens. The
//! list itself is `menu::look`. The values and where they come from are in
//! `reference/select.md`: change them together.

use gpui::Hsla;
use gpui::component::IconName;

use crate::Skin;
#[cfg(feature = "windows")]
use crate::look::argb;
use crate::look::{Look, Palette, look};
use crate::menu::look::MenuLook;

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

/// Where the list of `skin` opens.
pub(crate) fn placement(skin: Skin) -> Placement {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => Placement::Over,
        #[cfg(feature = "windows")]
        Skin::Windows => Placement::Over,
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => Placement::Below(6.),
    }
}

/// The list of a select with a search, which opens below the trigger in every skin: with
/// the field on top, the chosen option can't lie on the trigger.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct SearchLook {
    /// From the trigger to the list.
    pub(crate) gap: f32,
    /// Between the field and the first option.
    pub(crate) field_gap: f32,
    /// The most that the options take before they scroll.
    pub(crate) list_height: f32,
    pub(crate) min_width: f32,
}

pub(crate) fn search_look(skin: Skin) -> SearchLook {
    match skin {
        // No source shows a list with a search on a Mac: estimates.
        #[cfg(feature = "macos")]
        Skin::Mac => SearchLook {
            gap: 4.,
            field_gap: 5.,
            list_height: 240.,
            min_width: 200.,
        },
        // `ComboBox`'s `MaxDropDownHeight` of 504, less the list's margins; the rest are
        // estimates.
        #[cfg(feature = "windows")]
        Skin::Windows => SearchLook {
            gap: 4.,
            field_gap: 4.,
            list_height: 492.,
            min_width: 200.,
        },
        // `GtkDropDown`: its list is at most 400 px, the search bar has padding 6.
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => SearchLook {
            gap: 6.,
            field_gap: 6.,
            list_height: 400.,
            min_width: 200.,
        },
    }
}

/// From the bottom of the trigger to the top of the list, which `Popup` calls the offset.
pub(crate) fn menu_offset(
    placement: Placement,
    menu: &MenuLook,
    trigger_height: f32,
    chosen: u16,
) -> f32 {
    match placement {
        Placement::Below(gap) => gap,
        Placement::Over => {
            let border = if menu.border.is_some() { 1. } else { 0. };
            let rows_above = f32::from(chosen) * (menu.row_height + menu.row_spacing);
            let chosen_center = border + menu.padding_y + rows_above + menu.row_height / 2.;
            -(trigger_height / 2. + chosen_center)
        }
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::{Placement, menu_offset, placement, search_look, trigger_look};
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
    fn each_skin_limits_the_height_of_a_searched_list() {
        let heights = SKINS.map(|skin| search_look(skin).list_height);
        assert_eq!(heights, [240., 492., 400.]);
    }

    #[test]
    fn gnome_opens_below_the_trigger() {
        let menu = menu_look(Skin::Adwaita, palette(false));
        assert_eq!(placement(Skin::Adwaita), Placement::Below(6.));
        let offset = menu_offset(placement(Skin::Adwaita), &menu, 34., 2);
        assert!((offset - 6.).abs() < f32::EPSILON);
    }

    #[test]
    fn macos_and_windows_open_with_the_chosen_option_over_the_trigger() {
        for skin in [Skin::Mac, Skin::Windows] {
            let menu = menu_look(skin, palette(false));
            let height = trigger_look(skin, palette(false)).face.metrics.height;
            let pitch = menu.row_height + menu.row_spacing;
            for chosen in 0..3_u16 {
                // The list's top, from the trigger's top, and the chosen row's center.
                let top = height + menu_offset(placement(skin), &menu, height, chosen);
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
