//! A push button: [`gpui::base::Button`] behaves, this module draws.

#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::Button as BaseButton;
use gpui::component::{Icon, IconName, Sizable as _};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, SharedString, StyleRefinement, Window, px,
};

use crate::Skin;
use crate::draw::{GROUP, edge_line, focus_rings, palette, surface};
use crate::look::{Look, look};
use crate::skin::text_size;
use crate::tooltip::{Tooltip, TooltipExt as _};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Whether to ring a control that is drawn as a button. Like the systems, only for those
/// who move with the keyboard.
pub(crate) fn ring_shown(focus: &FocusHandle, disabled: bool, window: &Window) -> bool {
    !disabled && focus.is_focused(window) && window.last_input_was_keyboard()
}

/// A size of its own for a button that its system draws so, such as one of an alert.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Shape {
    pub(crate) height: f32,
    pub(crate) radius: f32,
    /// Left and right of a label alone.
    pub(crate) padding: f32,
}

/// What a button shows, and a toggle, which the systems draw as a button.
pub(crate) struct Face {
    pub(crate) look: Look,
    pub(crate) skin: Skin,
    pub(crate) disabled: bool,
    pub(crate) ring: bool,
    pub(crate) icon: Option<IconName>,
    pub(crate) label: Option<SharedString>,
    /// What stands after the label, such as the arrow of a button with a menu.
    pub(crate) trailing: Option<AnyElement>,
    pub(crate) tooltip: Option<SharedString>,
}

impl Face {
    /// Draws `element`, an unstyled control of `gpui::base`, with `style` over the look.
    pub(crate) fn draw<E>(self, element: E, style: &StyleRefinement) -> E
    where
        E: StatefulInteractiveElement + ParentElement + Styled + FluentBuilder,
    {
        let Self {
            look,
            skin,
            disabled,
            ring,
            icon,
            label,
            trailing,
            tooltip,
        } = self;
        let metrics = look.metrics;
        let paint = if disabled { look.disabled } else { look.rest };
        let icon_only = icon.is_some() && label.is_none() && trailing.is_none();
        let padding = if icon.is_some() {
            metrics.padding_with_icon
        } else {
            metrics.padding
        };

        let mut element = element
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
            .map(|this| surface(this, &look, paint, disabled));
        // The base button drops these while disabled, but its toggle keeps them.
        if !disabled {
            element = element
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
        }
        if let Some(text) = tooltip {
            element = element.native_tooltip(Tooltip::new(text).skin(skin));
        }
        element.style().refine(style);

        element
            .children(icon.map(|icon| Icon::new(icon).with_size(px(metrics.icon_size))))
            .children(label)
            .children(trailing)
            .children(
                look.edge
                    .filter(|_| !disabled)
                    .map(|(side, color)| edge_line(metrics, side, color)),
            )
            .children(
                ring.then(|| focus_rings(metrics.radius, metrics.border, look.focus))
                    .into_iter()
                    .flatten(),
            )
    }
}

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
    shape: Option<Shape>,
    /// For a button that opens a popup: whether it is open.
    expanded: Option<bool>,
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
            shape: None,
            expanded: None,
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

    /// Gives the button the size of `shape`, or keeps the skin's.
    pub(crate) fn shape(mut self, shape: Option<Shape>) -> Self {
        self.shape = shape;
        self
    }

    /// Whether the button takes no presses.
    pub(crate) fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Makes the button one that opens a popup of this skin: it stays pressed while
    /// `open`, and shows no tooltip then.
    pub(crate) fn opening(mut self, skin: Option<Skin>, open: bool) -> Self {
        self.skin = self.skin.or(skin);
        self.expanded = Some(open);
        if open {
            self.tooltip = None;
        }
        self
    }

    /// Calls `handler` on a click after the handler the button already has.
    pub(crate) fn then_on_click(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let first = self.on_click.take();
        self.on_click = Some(Rc::new(move |event, window, cx| {
            if let Some(first) = &first {
                first(event, window, cx);
            }
            handler(window, cx);
        }));
        self
    }

    /// Its own skin, or else the application's.
    fn effective_skin(&self, cx: &App) -> Skin {
        self.skin.unwrap_or_else(|| crate::skin(cx))
    }

    fn look(&self, cx: &App) -> Look {
        let skin = self.effective_skin(cx);
        let mut look = look(skin, self.primary, palette(cx));
        look.metrics.text_size = text_size(skin, look.metrics.text_size, cx);
        if let Some(shape) = self.shape {
            look.metrics.height = shape.height;
            look.metrics.radius = shape.radius;
            look.metrics.padding = shape.padding;
        }
        look
    }
}

impl Styled for Button {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.effective_skin(cx);
        let mut look = self.look(cx);
        if self.expanded == Some(true) {
            look.rest = look.pressed;
            look.hover = look.pressed;
        }
        let disabled = self.disabled;
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let name = self.accessibility_label.or_else(|| self.label.clone());

        let mut button = BaseButton::new(self.id)
            .track_focus(&focus_handle)
            .disabled(disabled);
        if let Some(name) = name {
            button = button.accessibility_label(name);
        }
        if let Some(expanded) = self.expanded {
            button = button.aria_expanded(expanded);
        }
        if let Some(handler) = self.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }
        let face = Face {
            look,
            skin,
            disabled,
            ring: ring_shown(&focus_handle, disabled, window),
            icon: self.icon,
            label: self.label,
            trailing: None,
            tooltip: self.tooltip,
        };
        face.draw(button, &self.style)
    }
}
