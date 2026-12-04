//! A push button: [`gpui::base::Button`] behaves, this module draws.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::Button as BaseButton;
use gpui::component::{ActiveTheme as _, Icon, IconName, Sizable as _, tooltip::Tooltip};
use gpui::prelude::*;
use gpui::{
    App, BoxShadow, ClickEvent, Div, ElementId, Hsla, SharedString, Stateful, StyleRefinement,
    Window, div, point, px,
};

use self::look::{FocusRing, Look, Metrics, Palette, Side, look};
use crate::Skin;

/// What the lines over the border find their button by, to follow its pressed state.
const GROUP: &str = "native-skin-button";

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A push button that looks like the system's. The builder methods have the names of
/// those of GPUI Kit's button, so it is written the same way, in `rsx!` too.
///
/// [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<IconName>,
    primary: bool,
    disabled: bool,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl Button {
    /// A button with this id, empty until it gets a label or an icon.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            primary: false,
            disabled: false,
            skin: None,
            tooltip: None,
            accessibility_label: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the text of the button.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the icon, shown before the label or alone.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Makes this the button of the main action, filled with the accent color.
    #[must_use]
    pub fn primary(mut self) -> Self {
        self.primary = true;
        self
    }

    /// Whether the button ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this button a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the text shown while the pointer rests on the button.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the name a screen reader announces, when the label is not it. A button
    /// with an icon alone needs one.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Calls `handler` on a click, and on Enter or Space while the button has focus.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    fn look(&self, cx: &App) -> Look {
        let theme = cx.theme();
        let palette = Palette {
            dark: theme.mode.is_dark(),
            accent: theme.primary,
            accent_foreground: theme.primary_foreground,
        };
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        look(skin, self.primary, palette)
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let look = self.look(cx);
        let metrics = look.metrics;
        let disabled = self.disabled;
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        // Like the systems, show the ring only to those who move with the keyboard.
        let ring = !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard();

        let paint = if disabled { look.disabled } else { look.rest };
        let icon_only = self.icon.is_some() && self.label.is_none();
        let padding = if self.icon.is_some() {
            metrics.padding_with_icon
        } else {
            metrics.padding
        };
        let name = self.accessibility_label.or_else(|| self.label.clone());

        let mut button = BaseButton::new(self.id)
            .track_focus(&focus_handle)
            .disabled(disabled)
            .group(GROUP)
            .relative()
            .flex_shrink_0()
            .cursor_default()
            .whitespace_nowrap()
            .h(px(metrics.height))
            .map(|this| {
                if icon_only {
                    this.w(px(metrics.height))
                } else {
                    this.px(px(padding))
                }
            })
            .gap(px(metrics.gap))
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
            .hover(|style| {
                style
                    .bg(look.hover.background)
                    .text_color(look.hover.foreground)
                    .border_color(look.hover.border)
            })
            .active(|style| {
                style
                    .bg(look.pressed.background)
                    .text_color(look.pressed.foreground)
                    .border_color(look.pressed.border)
            });

        if let Some(name) = name {
            button = button.accessibility_label(name);
        }
        if let Some(handler) = self.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }
        if let Some(tooltip) = self.tooltip {
            button =
                button.tooltip(move |window, cx| Tooltip::new(tooltip.clone()).build(window, cx));
        }
        button.style().refine(&self.style);

        button
            .children(
                self.icon
                    .map(|icon| Icon::new(icon).with_size(px(metrics.icon_size))),
            )
            .children(self.label)
            .children(
                look.edge
                    .filter(|_| !disabled)
                    .map(|(side, color)| edge_line(metrics, side, color)),
            )
            .children(
                ring.then(|| focus_rings(metrics, look.focus))
                    .into_iter()
                    .flatten(),
            )
    }
}

/// A box over the button, `outset` pixels past its outer edge on every side.
fn overlay(metrics: Metrics, outset: f32) -> Div {
    // Absolute positions count from inside the border.
    let inset = px(-(outset + metrics.border));
    div()
        .absolute()
        .top(inset)
        .right(inset)
        .bottom(inset)
        .left(inset)
        .rounded(px((metrics.radius + outset).max(0.)))
}

/// The second border line of one side, gone while the button is pressed.
fn edge_line(metrics: Metrics, side: Side, color: Hsla) -> Stateful<Div> {
    overlay(metrics, 0.)
        // Only an element with an id can follow a group's pressed state.
        .id("edge")
        .map(|this| match side {
            Side::Top => this.border_t_1(),
            Side::Bottom => this.border_b_1(),
        })
        .border_color(color)
        .group_active(GROUP, |style| style.border_color(gpui::transparent_black()))
}

fn focus_rings(metrics: Metrics, ring: FocusRing) -> impl Iterator<Item = Div> {
    let outer = overlay(metrics, ring.offset + ring.width)
        .debug_selector(|| FOCUS_RING_SELECTOR.to_owned())
        .border(px(ring.width))
        .border_color(ring.color);
    let inner = ring
        .inner
        .map(|color| overlay(metrics, 1.).border(px(1.)).border_color(color));
    std::iter::once(outer).chain(inner)
}

/// How tests find the focus ring.
const FOCUS_RING_SELECTOR: &str = "native-skin-focus-ring";
