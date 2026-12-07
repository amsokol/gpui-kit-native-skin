//! Which side of its trigger a popover goes to, and where its arrow stands. `gpui::base`
//! places the panel at the anchor it is given and only slides it into the window, so a
//! popover with no room on its side is given the anchor of the other one.

use gpui::{Anchor, Bounds, Edges, Pixels, Size, px};

use crate::draw::Edge;

/// The anchor of the other side of the trigger.
fn opposite(anchor: Anchor) -> Anchor {
    match anchor {
        Anchor::TopLeft => Anchor::BottomLeft,
        Anchor::TopCenter => Anchor::BottomCenter,
        Anchor::TopRight => Anchor::BottomRight,
        Anchor::BottomLeft => Anchor::TopLeft,
        Anchor::BottomCenter => Anchor::TopCenter,
        Anchor::BottomRight => Anchor::TopRight,
        Anchor::LeftCenter => Anchor::RightCenter,
        Anchor::RightCenter => Anchor::LeftCenter,
    }
}

/// What is between the trigger and the window's edge on the side `anchor` puts the panel,
/// less what is kept free there, and how much of that a `panel` takes.
fn room(
    anchor: Anchor,
    trigger: Bounds<Pixels>,
    panel: Size<Pixels>,
    window: Size<Pixels>,
    kept: Edges<Pixels>,
) -> (Pixels, Pixels) {
    match anchor {
        Anchor::TopLeft | Anchor::TopCenter | Anchor::TopRight => {
            (window.height - kept.bottom - trigger.bottom(), panel.height)
        }
        Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight => {
            (trigger.top() - kept.top, panel.height)
        }
        // The panel's left side at the trigger's right one.
        Anchor::LeftCenter => (window.width - kept.right - trigger.right(), panel.width),
        Anchor::RightCenter => (trigger.left() - kept.left, panel.width),
    }
}

/// `wanted`, or the anchor of the other side when the panel, `gap` from the trigger, has
/// no room on this one and more on that. `wanted` is an anchor of a window that reads
/// from the left; `mirrored` says it reads from the right.
pub(super) fn fitting(
    wanted: Anchor,
    mirrored: bool,
    trigger: Bounds<Pixels>,
    panel: Size<Pixels>,
    gap: Pixels,
    window: Size<Pixels>,
    kept: Edges<Pixels>,
) -> Anchor {
    // Only the two sides change places in a mirrored window.
    let seen = match wanted {
        Anchor::LeftCenter | Anchor::RightCenter if mirrored => opposite(wanted),
        _ => wanted,
    };
    let (here, needed) = room(seen, trigger, panel, window, kept);
    let (there, _) = room(opposite(seen), trigger, panel, window, kept);
    if here >= needed + gap || there <= here {
        wanted
    } else {
        opposite(wanted)
    }
}

/// The radius of the corners of a panel with an arrow `width` wide whose shorter side is
/// `length` long: `radius`, less where the arrow needs the room, never below `least`.
pub(super) fn corner(length: Pixels, width: f32, radius: f32, least: f32) -> f32 {
    ((f32::from(length) - width) / 2.).min(radius).max(least)
}

/// The side of `panel` that faces `trigger`, and where along it an arrow `width` wide
/// points, clear of corners of `radius`. None for a panel that covers its trigger.
pub(super) fn pointing(
    trigger: Bounds<Pixels>,
    panel: Bounds<Pixels>,
    width: f32,
    radius: f32,
) -> Option<(Edge, Pixels)> {
    let slack = px(0.5);
    let edge = if panel.top() >= trigger.bottom() - slack {
        Edge::Top
    } else if panel.bottom() <= trigger.top() + slack {
        Edge::Bottom
    } else if panel.left() >= trigger.right() - slack {
        Edge::Left
    } else if panel.right() <= trigger.left() + slack {
        Edge::Right
    } else {
        return None;
    };
    let (target, start, end) = match edge {
        Edge::Top | Edge::Bottom => (trigger.center().x, panel.left(), panel.right()),
        Edge::Left | Edge::Right => (trigger.center().y, panel.top(), panel.bottom()),
    };
    let clear = px(radius + width / 2.);
    let at = if end - start < clear + clear {
        start + (end - start) / 2.
    } else {
        target.max(start + clear).min(end - clear)
    };
    Some((edge, at))
}

#[cfg(test)]
mod tests {
    use gpui::{Anchor, Bounds, Edges, Pixels, point, px, size};

    use super::{corner, fitting, pointing};
    use crate::draw::Edge;

    fn bounds(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), size(px(width), px(height)))
    }

    fn fit(wanted: Anchor, mirrored: bool, trigger: Bounds<Pixels>) -> Anchor {
        fitting(
            wanted,
            mirrored,
            trigger,
            size(px(200.), px(100.)),
            px(10.),
            size(px(600.), px(400.)),
            Edges::all(px(4.)),
        )
    }

    #[test]
    fn a_popover_with_no_room_goes_to_the_other_side() {
        let high = bounds(250., 20., 80., 24.);
        let low = bounds(250., 360., 80., 24.);
        assert_eq!(fit(Anchor::TopCenter, false, high), Anchor::TopCenter);
        assert_eq!(fit(Anchor::TopCenter, false, low), Anchor::BottomCenter);
        assert_eq!(fit(Anchor::BottomLeft, false, high), Anchor::TopLeft);
        let left = bounds(10., 200., 80., 24.);
        assert_eq!(fit(Anchor::RightCenter, false, left), Anchor::LeftCenter);
        assert_eq!(fit(Anchor::LeftCenter, false, left), Anchor::LeftCenter);
        // Mirrored, LeftCenter puts the panel on the left, where there is no room.
        assert_eq!(fit(Anchor::LeftCenter, true, left), Anchor::RightCenter);
    }

    #[test]
    fn with_room_nowhere_it_takes_the_side_with_more() {
        let middle = bounds(250., 80., 80., 300.);
        assert_eq!(fit(Anchor::TopCenter, false, middle), Anchor::BottomCenter);
        assert_eq!(
            fit(Anchor::BottomCenter, false, middle),
            Anchor::BottomCenter
        );
    }

    #[test]
    fn the_arrow_stands_on_the_side_that_faces_the_trigger() {
        let trigger = bounds(100., 100., 80., 24.);
        let at = |panel| pointing(trigger, panel, 24., 15.);
        assert_eq!(
            at(bounds(40., 136., 200., 100.)),
            Some((Edge::Top, px(140.)))
        );
        assert_eq!(
            at(bounds(40., 0., 200., 88.)),
            Some((Edge::Bottom, px(140.)))
        );
        assert_eq!(
            at(bounds(192., 60., 200., 100.)),
            Some((Edge::Left, px(112.)))
        );
        assert_eq!(
            at(bounds(0., 60., 88., 100.)),
            Some((Edge::Right, px(112.)))
        );
        assert_eq!(at(bounds(60., 90., 200., 100.)), None);
        // Slid into the window, it keeps the arrow off its corner.
        assert_eq!(
            at(bounds(130., 136., 200., 100.)),
            Some((Edge::Top, px(157.)))
        );
    }

    #[test]
    fn a_short_edge_has_smaller_corners_for_its_arrow() {
        let radius = |length| corner(px(length), 30., 20., 10.);
        for (length, expected) in [(200., 20.), (70., 20.), (60., 15.), (50., 10.), (0., 10.)] {
            assert!((radius(length) - expected).abs() < 0.01, "{length}");
        }
    }
}
