//! What a popover looks like in each skin: the panel of a menu, with the padding, the
//! radius and the arrow of the system's popover. The values and where they come from are
//! in `reference/popover.md`: change them together.

use gpui::{Anchor, BoxShadow, FontWeight, Hsla};
#[cfg(feature = "macos")]
use gpui::{point, px};

use crate::Skin;
use crate::draw::Arrow;
#[cfg(feature = "adwaita")]
use crate::draw::POINTED;
#[cfg(feature = "macos")]
use crate::draw::Piece;
#[cfg(any(feature = "macos", feature = "adwaita"))]
use crate::draw::Rim;
use crate::look::Palette;
#[cfg(any(feature = "macos", feature = "adwaita"))]
use crate::look::black;
#[cfg(feature = "macos")]
use crate::look::white;
use crate::menu::look::{MenuLook, menu_look};

#[derive(Debug)]
pub(super) struct PopoverLook {
    pub(super) background: Hsla,
    pub(super) text: Hsla,
    pub(super) text_size: f32,
    pub(super) text_weight: FontWeight,
    pub(super) border: Option<Hsla>,
    pub(super) radius: f32,
    /// The radius of a panel too short for the arrow between two corners of `radius`.
    pub(super) least_radius: f32,
    pub(super) shadows: Vec<BoxShadow>,
    /// Top, right, bottom and left of the content.
    pub(super) padding: [f32; 4],
    pub(super) min_width: f32,
    pub(super) max_width: Option<f32>,
    pub(super) min_height: f32,
    /// Which side of the trigger it opens on.
    pub(super) anchor: Anchor,
    pub(super) arrow: Option<Arrow>,
    /// Between the trigger and a panel with no arrow.
    pub(super) gap: f32,
}

pub(super) fn popover_look(skin: Skin, palette: Palette) -> PopoverLook {
    let menu = menu_look(skin, palette);
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(menu, palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(menu),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(menu),
    }
}

/// The menu's panel as a popover with nothing of its own around the content.
fn panel(menu: MenuLook) -> PopoverLook {
    PopoverLook {
        background: menu.background,
        text: menu.row.foreground,
        text_size: menu.text_size,
        text_weight: gpui::FontWeight::NORMAL,
        border: menu.border,
        radius: menu.radius,
        least_radius: menu.radius,
        shadows: menu.shadows,
        padding: [0.; 4],
        min_width: 0.,
        max_width: None,
        min_height: 0.,
        anchor: Anchor::TopCenter,
        arrow: None,
        gap: 0.,
    }
}

#[cfg(any(feature = "macos", feature = "adwaita"))]
fn rim(color: Hsla, width: f32, out: f32) -> Rim {
    Rim { color, width, out }
}

/// The shape of the arrow of Apple's popover, from its UI kit, without the flat ends the
/// kit draws along the panel's edge. It is drawn smaller than the kit's.
#[cfg(feature = "macos")]
const ROUNDED: &[Piece] = &[
    Piece::Curve {
        to: (-0.366, 0.047),
        from: (-0.43, 0.),
        into: (-0.397, 0.005),
    },
    Piece::Curve {
        to: (-0.279, 0.271),
        from: (-0.335, 0.09),
        into: (-0.305, 0.183),
    },
    Piece::Line(-0.204, 0.524),
    Piece::Line(-0.112, 0.839),
    Piece::Curve {
        to: (0., 1.),
        from: (-0.074, 0.971),
        into: (-0.038, 1.),
    },
    Piece::Curve {
        to: (0.112, 0.839),
        from: (0.038, 1.),
        into: (0.074, 0.971),
    },
    Piece::Line(0.204, 0.524),
    Piece::Line(0.279, 0.271),
    Piece::Curve {
        to: (0.366, 0.047),
        from: (0.305, 0.183),
        into: (0.335, 0.09),
    },
    Piece::Curve {
        to: (0.5, 0.),
        from: (0.397, 0.005),
        into: (0.43, 0.),
    },
];

#[cfg(feature = "macos")]
fn mac(menu: MenuLook, palette: Palette) -> PopoverLook {
    let mut look = panel(menu);
    // The popover's shadow under the glass of the menu, whose first is the drop shadow.
    // The ring and the glow are the menu's lines, for the arrow.
    let (drop, blur, ring, glow) = if palette.dark {
        (black(0.45), 48., black(0.8), white(0.16))
    } else {
        (black(0.25), 46., black(0.2), white(0.06))
    };
    if let Some(shadow) = look.shadows.first_mut() {
        shadow.color = drop;
        shadow.offset = point(px(0.), px(18.));
        shadow.blur_radius = px(blur);
    }
    look.radius = 20.;
    look.least_radius = 8.;
    look.padding = [10., 14., 10., 14.];
    look.arrow = Some(Arrow {
        width: 22.,
        height: 6.5,
        outline: ROUNDED,
        lines: [
            Some(rim(ring, 0.5, 0.25)),
            Some(rim(glow, 1., -0.5)),
            // The light on the glass's upper and lower edges.
            Some(rim(white(0.15), 0.5, -0.25)),
        ],
    });
    look.gap = 4.;
    look
}

/// `WinUI`'s `FlyoutPresenter`.
#[cfg(feature = "windows")]
fn windows(menu: MenuLook) -> PopoverLook {
    let mut look = panel(menu);
    look.padding = [15., 16., 17., 16.];
    look.min_width = 96.;
    look.max_width = Some(456.);
    look.min_height = 40.;
    look.anchor = Anchor::BottomCenter;
    look.gap = 4.;
    look
}

/// libadwaita's popover.
#[cfg(feature = "adwaita")]
fn adwaita(menu: MenuLook) -> PopoverLook {
    let mut look = panel(menu);
    // GTK makes a short panel longer and keeps its corners.
    look.least_radius = look.radius;
    look.padding = [8.; 4];
    look.arrow = Some(Arrow {
        width: 24.,
        height: 12.,
        outline: POINTED,
        lines: [Some(rim(black(0.05), 1., 0.5)), None, None],
    });
    look
}

#[cfg(test)]
mod tests {
    use gpui::{Anchor, rgb};

    use super::popover_look;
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
    fn each_system_has_its_popover() {
        for dark in [false, true] {
            let look = |skin| popover_look(skin, palette(dark));
            let (mac, windows, gnome) = (look(Skin::Mac), look(Skin::Windows), look(Skin::Adwaita));
            assert_eq!(
                [mac.radius, windows.radius, gnome.radius],
                [20., 8., 15.],
                "{dark}"
            );
            assert!(mac.arrow.is_some() && gnome.arrow.is_some());
            assert!(windows.arrow.is_none());
            assert_eq!(
                [mac.anchor, windows.anchor, gnome.anchor],
                [Anchor::TopCenter, Anchor::BottomCenter, Anchor::TopCenter]
            );
            assert!(windows.border.is_some() && gnome.border.is_none());
            assert_eq!(mac.text.l > 0.5, dark);
        }
    }

    #[test]
    fn every_line_around_the_panel_goes_on_around_the_arrow() {
        for skin in [Skin::Mac, Skin::Adwaita] {
            for dark in [false, true] {
                let look = popover_look(skin, palette(dark));
                let lines = look.arrow.unwrap().lines;
                // A shadow with no blur is a line along the panel's edge.
                let edges = look
                    .shadows
                    .iter()
                    .filter(|shadow| shadow.blur_radius == gpui::px(0.));
                for edge in edges {
                    assert!(
                        lines.iter().flatten().any(|line| line.color == edge.color),
                        "{skin:?} {dark}: {edge:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_macs_arrow_ends_where_it_should() {
        let arrow = popover_look(Skin::Mac, palette(false)).arrow.unwrap();
        assert!(matches!(
            arrow.outline.last(),
            Some(crate::draw::Piece::Curve { to: (0.5, 0.), .. })
        ));
    }
}
