//! A link: [`gpui::base::Link`] behaves, the skin draws it.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::Link as BaseLink;
use gpui::prelude::*;
use gpui::{AnyElement, App, ClickEvent, ElementId, SharedString, StyleRefinement, Window, px};

use crate::Skin;
use crate::button::ring_shown;
use crate::draw::{focus_rings, palette};
use crate::skin::text_size;
use crate::tooltip::{Tooltip, TooltipExt as _};
use look::link_look;

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type OpenHandler = Rc<dyn Fn(&str, &ClickEvent, &mut Window, &mut App)>;

/// A link, drawn as the system's. What it shows are its children, as with GPUI Kit's
/// link, whose builder methods have the same names.
///
/// A click, and Enter or Space while it has focus, opens [`Link::href`] with the
/// system's browser and then calls [`Link::on_click`].
///
/// [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Link {
    id: ElementId,
    href: Option<SharedString>,
    disabled: bool,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    open_with: Option<OpenHandler>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Link {
    /// A link with this id, which leads nowhere and is empty until it gets a child.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            href: None,
            disabled: false,
            skin: None,
            tooltip: None,
            accessibility_label: None,
            on_click: None,
            open_with: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Sets where the link leads.
    #[must_use]
    pub fn href(mut self, href: impl Into<SharedString>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// Opens [`Link::href`] with `open` in place of the system's browser, for a link
    /// that leads inside the application.
    #[must_use]
    pub fn open_with(
        mut self,
        open: impl Fn(&str, &ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.open_with = Some(Rc::new(open));
        self
    }

    /// Calls `handler` when the link is followed, after [`Link::href`] is opened.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Whether the link ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this link a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the text shown while the pointer rests on the link.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the name a screen reader announces, when the content is not it.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for Link {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Link {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Link {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let look = link_look(skin, palette(cx));
        let disabled = self.disabled;
        // The base link keeps its focus handle in the state of its id, and takes none.
        // It is rendered below in this element, so both read the same one.
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ring = ring_shown(&focus_handle, disabled, window);
        let paint = if disabled { look.disabled } else { look.rest };

        let mut link = BaseLink::new(self.id)
            .disabled(disabled)
            .debug_selector(|| "native-skin-link".to_owned())
            .relative()
            .flex()
            .flex_shrink_0()
            .items_center()
            .whitespace_nowrap()
            .h(px(look.height))
            .px(px(look.padding))
            .rounded(px(look.radius))
            .bg(paint.background)
            .text_color(paint.text)
            .text_size(px(text_size(skin, look.text_size, cx)))
            .when(look.underline, Styled::underline)
            .map(|this| {
                if disabled {
                    this.cursor_default().opacity(look.disabled_opacity)
                } else {
                    this.cursor_pointer()
                        .hover(|style| style.bg(look.hover.background).text_color(look.hover.text))
                        .active(|style| {
                            style
                                .bg(look.pressed.background)
                                .text_color(look.pressed.text)
                        })
                }
            });
        if let Some(href) = self.href {
            let open = self
                .open_with
                .unwrap_or_else(|| Rc::new(|href, _, _, cx| cx.open_url(href)));
            link = link
                .href(href)
                .open_with(move |href, event, window, cx| open(href, event, window, cx));
        }
        if let Some(handler) = self.on_click {
            link = link.on_activate(move |event, window, cx| handler(event, window, cx));
        }
        if let Some(label) = self.accessibility_label {
            link = link.accessibility_label(label);
        }
        if let Some(text) = self.tooltip {
            link = link.native_tooltip(Tooltip::new(text).skin(skin));
        }
        link.style().refine(&self.style);

        link.children(self.children)
            .children(
                ring.then(|| focus_rings(look.radius, 0., look.focus))
                    .into_iter()
                    .flatten(),
            )
            .render(window, cx)
    }
}
