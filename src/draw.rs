//! What the controls draw alike: the face of a control, and the lines laid over it.

use gpui::component::ActiveTheme as _;
use gpui::prelude::*;
use gpui::{
    App, Background, Bounds, Div, Hsla, PathBuilder, Pixels, Point, Stateful, StyleRefinement,
    Window, div, point, px,
};

use crate::look::{FocusArea, FocusRing, Look, Metrics, Paint, Palette, Side};

/// The group of a control's root, by which the lines over its border follow its pressed
/// state.
pub(crate) const GROUP: &str = "native-skin-control";

/// How tests find the focus ring.
pub(crate) const FOCUS_RING_SELECTOR: &str = "native-skin-focus-ring";

/// The colors the looks take from the application's theme.
pub(crate) fn palette(cx: &App) -> Palette {
    let theme = cx.theme();
    Palette {
        dark: theme.mode.is_dark(),
        accent: theme.primary,
        accent_foreground: theme.primary_foreground,
        background: theme.background,
    }
}

/// Gives `element` the shape, colors and text of a control in the state `paint`.
pub(crate) fn surface<E: Styled + FluentBuilder>(
    element: E,
    look: &Look,
    paint: Paint,
    disabled: bool,
) -> E {
    let metrics = look.metrics;
    element
        .rounded(px(metrics.radius))
        .when(metrics.border > 0., |this| {
            this.border(px(metrics.border)).border_color(paint.border)
        })
        .bg(paint.background)
        .text_color(paint.foreground)
        .text_size(px(metrics.text_size))
        .font_weight(metrics.text_weight)
        .when(disabled, |this| this.opacity(look.disabled_opacity))
}

/// A box over the control, `outset` pixels past its outer edge on every side.
pub(crate) fn overlay(radius: f32, border: f32, outset: f32) -> Div {
    // Absolute positions count from inside the border.
    let inset = px(-(outset + border));
    div()
        .absolute()
        .top(inset)
        .right(inset)
        .bottom(inset)
        .left(inset)
        .rounded(px((radius + outset).max(0.)))
}

/// Gives `child` the style it has while its control is pressed. GPUI tells an element of
/// the press only if it has a hitbox, which a style for the pointer gives it, even an empty
/// one: `group_active` alone changes nothing.
pub(crate) fn while_pressed(
    child: Stateful<Div>,
    style: impl FnOnce(StyleRefinement) -> StyleRefinement,
) -> Stateful<Div> {
    child
        .group_hover(GROUP, |style| style)
        .group_active(GROUP, style)
}

/// The second border line of one side, gone while the control is pressed.
pub(crate) fn edge_line(metrics: Metrics, side: Side, color: Hsla) -> Stateful<Div> {
    let line = overlay(metrics.radius, metrics.border, 0.)
        .id("edge")
        .map(|this| match side {
            Side::Top => this.border_t_1(),
            Side::Bottom => this.border_b_1(),
        })
        .border_color(color);
    while_pressed(line, |style| style.border_color(gpui::transparent_black()))
}

/// The rings around an element of this corner radius and border width, as its children.
pub(crate) fn focus_rings(radius: f32, border: f32, ring: FocusRing) -> impl Iterator<Item = Div> {
    let outer = overlay(radius, border, ring.offset + ring.width)
        .debug_selector(|| FOCUS_RING_SELECTOR.to_owned())
        .border(px(ring.width))
        .border_color(ring.color);
    let inner = ring.inner.map(move |color| {
        overlay(radius, border, 1.)
            .border(px(1.))
            .border_color(color)
    });
    std::iter::once(outer).chain(inner)
}

/// The focus ring around a whole control, label included, as a child of its root.
pub(crate) fn ring_around(ring: FocusRing, area: FocusArea) -> Div {
    // The rings go `reach` past their parent, so the parent makes up the rest.
    let reach = ring.offset + ring.width;
    div()
        .absolute()
        .top(px(reach - area.y))
        .bottom(px(reach - area.y))
        .left(px(reach - area.x))
        .right(px(reach - area.x))
        .children(focus_rings(area.radius, 0., ring))
}

/// A side of a panel that an arrow stands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

/// A piece of an arrow's outline. A place in it is `(along, out)`: from -0.5 to 0.5 of
/// the width across the arrow, and from 0 at its base to 1 at its tip.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Piece {
    Line(f32, f32),
    /// A curve to `to`, by two control points.
    Curve {
        to: (f32, f32),
        from: (f32, f32),
        into: (f32, f32),
    },
}

/// The outline of a straight arrow, from one end of its base to the other.
pub(crate) const POINTED: &[Piece] = &[Piece::Line(0., 1.), Piece::Line(0.5, 0.)];

/// An arrow of a panel toward what it opened from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Arrow {
    pub(crate) width: f32,
    pub(crate) height: f32,
    /// From `(-0.5, 0)` on.
    pub(crate) outline: &'static [Piece],
    /// The lines along the panel's edge, which go on along the arrow's two sides.
    pub(crate) lines: [Option<Rim>; 3],
}

/// A line along an edge.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Rim {
    pub(crate) color: Hsla,
    pub(crate) width: f32,
    /// How far outside the edge its middle is, negative for inside.
    pub(crate) out: f32,
}

/// Paints `arrow` past the side `edge` of `panel`, its middle at `at` along that side.
pub(crate) fn paint_arrow(
    window: &mut Window,
    panel: Bounds<Pixels>,
    edge: Edge,
    at: Pixels,
    arrow: Arrow,
    fill: impl Into<Background>,
) {
    let place = |(along, out): (f32, f32)| -> Point<Pixels> {
        let along = at + px(along * arrow.width);
        let out = px(out * arrow.height);
        match edge {
            Edge::Top => point(along, panel.top() - out),
            Edge::Bottom => point(along, panel.bottom() + out),
            Edge::Left => point(panel.left() - out, along),
            Edge::Right => point(panel.right() + out, along),
        }
    };
    // The outline, moved `shift` of the arrow's height outward.
    let trace = |path: &mut PathBuilder, shift: f32| {
        let at = |(along, out): (f32, f32)| place((along, out + shift));
        for piece in arrow.outline {
            match *piece {
                Piece::Line(along, out) => path.line_to(at((along, out))),
                Piece::Curve { to, from, into } => {
                    path.cubic_bezier_to(at(to), at(from), at(into));
                }
            }
        }
    };
    // The fill reaches a pixel into the panel, over its border.
    let inside = -1. / arrow.height;
    let mut path = PathBuilder::fill();
    path.move_to(place((-0.5, inside)));
    path.line_to(place((-0.5, 0.)));
    trace(&mut path, 0.);
    path.line_to(place((0.5, inside)));
    path.close();
    if let Ok(path) = path.build() {
        window.paint_path(path, fill);
    }
    for rim in arrow.lines.into_iter().flatten() {
        let shift = rim.out / arrow.height;
        let mut path = PathBuilder::stroke(px(rim.width));
        path.move_to(place((-0.5, shift)));
        trace(&mut path, shift);
        if let Ok(path) = path.build() {
            window.paint_path(path, rim.color);
        }
    }
}
