//! Where a menu goes. GPUI's `anchored` does the fitting: a menu with no room on one side
//! of what it hangs from goes to the other, and slides into the window.

use gpui::{Anchor, Bounds, Pixels, Point, point, px, size};

use crate::Skin;

/// What a menu opens from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum At {
    /// A place in the window, such as the pointer's.
    Pointer(Point<Pixels>),
    /// The button the menu hangs from.
    Control(Bounds<Pixels>),
}

impl At {
    pub(crate) fn target(self) -> Bounds<Pixels> {
        match self {
            Self::Pointer(point) => Bounds::new(point, size(px(0.), px(0.))),
            Self::Control(bounds) => bounds,
        }
    }
}

/// A corner of the menu put on a corner of its target, and moved off it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Place {
    pub(crate) target: Bounds<Pixels>,
    pub(crate) corner: Anchor,
    pub(crate) anchor: Anchor,
    pub(crate) offset: Point<Pixels>,
}

/// The height and width of the arrow of a menu of GNOME, as GTK has them.
pub(crate) const TAIL_HEIGHT: f32 = 12.;
pub(crate) const TAIL_WIDTH: f32 = 24.;

/// Where the menu of `skin` opens `at`.
pub(crate) fn place(skin: Skin, at: At) -> Place {
    let target = at.target();
    let (corner, anchor, gap) = match (skin, at) {
        // GTK centers a menu on what it points at, past its arrow.
        #[cfg(feature = "adwaita")]
        (Skin::Adwaita, _) => (Anchor::BottomCenter, Anchor::TopCenter, TAIL_HEIGHT),
        // A point has all its corners in one place; the opposite ones let the menu go
        // to the other side both ways.
        #[cfg(any(feature = "macos", feature = "windows"))]
        (_, At::Pointer(_)) => (Anchor::BottomRight, Anchor::TopLeft, 0.),
        #[cfg(any(feature = "macos", feature = "windows"))]
        (_, At::Control(_)) => (Anchor::BottomLeft, Anchor::TopLeft, 4.),
    };
    Place {
        target,
        corner,
        anchor,
        offset: point(px(0.), px(gap)),
    }
}

/// Where a submenu opens beside the row `row`. `edge` is what the panel has between its
/// edge and a row, to the sides and above; `overlap` how far the submenu covers the menu.
pub(crate) fn beside(row: Bounds<Pixels>, edge: Point<f32>, overlap: f32) -> Place {
    Place {
        target: row,
        corner: Anchor::TopRight,
        anchor: Anchor::TopLeft,
        // Its first row level with the one it comes from.
        offset: point(px(edge.x - overlap), px(-edge.y)),
    }
}

/// The arrow of a menu drawn at `panel` toward `target`: whether it is on top, and where
/// its tip is across the window. It stays clear of the panel's corners.
pub(crate) fn tail(target: Bounds<Pixels>, panel: Bounds<Pixels>, radius: f32) -> (bool, Pixels) {
    let on_top = panel.center().y >= target.center().y;
    let clear = px(radius + TAIL_WIDTH / 2.);
    let x = target
        .center()
        .x
        .min(panel.right() - clear)
        .max(panel.left() + clear);
    (on_top, x)
}

#[cfg(test)]
mod tests {
    use gpui::{Anchor, Bounds, Pixels, point, px, size};

    use super::{At, TAIL_HEIGHT, beside, place, tail};
    use crate::Skin;

    fn bounds(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    #[test]
    fn a_menu_opens_at_the_pointer_and_below_a_button() {
        let pointer = At::Pointer(point(px(10.), px(20.)));
        let button = At::Control(bounds(10., 20., 80., 24.));
        for skin in [Skin::Mac, Skin::Windows] {
            let place_ = place(skin, pointer);
            assert_eq!(place_.anchor, Anchor::TopLeft, "{skin:?}");
            assert_eq!(place_.offset, point(px(0.), px(0.)), "{skin:?}");
            let below = place(skin, button);
            assert_eq!(
                (below.corner, below.anchor),
                (Anchor::BottomLeft, Anchor::TopLeft)
            );
            assert_eq!(below.offset, point(px(0.), px(4.)), "{skin:?}");
        }
        for at in [pointer, button] {
            let place_ = place(Skin::Adwaita, at);
            assert_eq!(
                (place_.corner, place_.anchor),
                (Anchor::BottomCenter, Anchor::TopCenter)
            );
            assert_eq!(place_.offset, point(px(0.), px(TAIL_HEIGHT)));
        }
    }

    #[test]
    fn a_submenu_lines_its_first_row_up() {
        let row = bounds(100., 50., 150., 28.);
        let place = beside(row, point(5., 4.), 4.);
        assert_eq!(place.target, row);
        assert_eq!(
            (place.corner, place.anchor),
            (Anchor::TopRight, Anchor::TopLeft)
        );
        assert_eq!(place.offset, point(px(1.), px(-4.)));
    }

    #[test]
    fn the_arrow_points_from_the_side_the_menu_is_on() {
        let target = bounds(100., 100., 40., 30.);
        // Below the target, centered on it.
        assert_eq!(
            tail(target, bounds(20., 142., 200., 100.), 15.),
            (true, px(120.))
        );
        // Above it, for lack of room.
        assert_eq!(
            tail(target, bounds(20., 0., 200., 88.), 15.),
            (false, px(120.))
        );
        // Slid away from the target's middle, the arrow keeps clear of the corners.
        assert_eq!(
            tail(target, bounds(112., 142., 200., 100.), 15.),
            (true, px(139.))
        );
        assert_eq!(
            tail(target, bounds(0., 142., 130., 100.), 15.),
            (true, px(103.))
        );
    }
}
