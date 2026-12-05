//! What the controls draw alike: the face of a control, and the lines laid over it.

use gpui::component::ActiveTheme as _;
use gpui::prelude::*;
use gpui::{App, BoxShadow, Div, Hsla, Stateful, div, point, px};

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
        .when_some(look.shadow.filter(|_| !disabled), |this, color| {
            this.shadow(vec![BoxShadow {
                color,
                offset: point(px(0.), px(0.5)),
                blur_radius: px(1.5),
                spread_radius: px(0.),
                inset: false,
            }])
        })
}

/// A box over the control, `outset` pixels past its outer edge on every side.
fn overlay(radius: f32, border: f32, outset: f32) -> Div {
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

/// The second border line of one side, gone while the control is pressed.
pub(crate) fn edge_line(metrics: Metrics, side: Side, color: Hsla) -> Stateful<Div> {
    overlay(metrics.radius, metrics.border, 0.)
        // Only an element with an id can follow a group's pressed state.
        .id("edge")
        .map(|this| match side {
            Side::Top => this.border_t_1(),
            Side::Bottom => this.border_b_1(),
        })
        .border_color(color)
        .group_active(GROUP, |style| style.border_color(gpui::transparent_black()))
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
