//! The path to the page shown: [`gpui::base::Button`] makes the items before it links,
//! this module draws.

mod look;
#[cfg(test)]
mod tests;

use std::panic::Location;
use std::rc::Rc;
use std::sync::Arc;

use gpui::base::{A11yDisabledExt as _, Button as BaseButton};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FontWeight, Role, SharedString, StyleRefinement,
    Window, div, px, svg,
};

use self::look::{BreadcrumbLook, Separator, breadcrumb_look};
use crate::Skin;
use crate::draw::{focus_rings, palette};
use crate::skin::text_size;

/// How tests find the whole breadcrumb.
const ROOT_SELECTOR: &str = "native-skin-breadcrumb";

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One step of a [`Breadcrumb`]'s path. The builder methods have the names of those of
/// GPUI Kit's breadcrumb item.
pub struct BreadcrumbItem {
    label: SharedString,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl BreadcrumbItem {
    /// An item with this text, which leads nowhere until it gets a handler.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            disabled: false,
            on_click: None,
        }
    }

    /// Whether the item ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Makes the item a link, which calls `handler` on a click, and on Enter or Space
    /// while it has focus. The last item of a path is no link.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl From<&'static str> for BreadcrumbItem {
    fn from(label: &'static str) -> Self {
        Self::new(label)
    }
}

impl From<String> for BreadcrumbItem {
    fn from(label: String) -> Self {
        Self::new(label)
    }
}

impl From<SharedString> for BreadcrumbItem {
    fn from(label: SharedString) -> Self {
        Self::new(label)
    }
}

/// The path to the page shown, as the system draws it: macOS's path control, Windows'
/// `BreadcrumbBar`, the path bar of GNOME Files. The builder methods have the names of
/// those of GPUI Kit's breadcrumb.
///
/// The last item is the page shown. An item before it is a link if it has a handler.
///
/// [`Styled`] methods apply on top of the skin's look of the whole path.
#[derive(IntoElement)]
pub struct Breadcrumb {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
    skin: Option<Skin>,
    style: StyleRefinement,
}

impl Breadcrumb {
    /// An empty path. Its id is the place in the code that calls this: give breadcrumbs
    /// made at one place, as in a loop, an [`Breadcrumb::id`] each.
    #[must_use]
    #[track_caller]
    pub fn new() -> Self {
        Self {
            id: ElementId::CodeLocation(*Location::caller()),
            items: Vec::new(),
            skin: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the id, in place of the one from the code.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }

    /// Adds an item to the end of the path.
    #[must_use]
    pub fn child(mut self, item: impl Into<BreadcrumbItem>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Adds items to the end of the path.
    #[must_use]
    pub fn children(mut self, items: impl IntoIterator<Item = impl Into<BreadcrumbItem>>) -> Self {
        self.items.extend(items.into_iter().map(Into::into));
        self
    }

    /// Gives this breadcrumb a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }
}

impl Default for Breadcrumb {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for Breadcrumb {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Breadcrumb {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = breadcrumb_look(skin, palette(cx));
        look.text_size = text_size(skin, look.text_size, cx);
        // A larger text of the user's gets a higher item.
        look.item_height = look.item_height.max((look.text_size * 1.2).ceil());

        let mut root = div()
            .id(self.id.clone())
            .debug_selector(|| ROOT_SELECTOR.to_owned())
            .role(Role::Navigation)
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap(px(look.gap))
            .whitespace_nowrap()
            .cursor_default()
            .text_size(px(look.text_size))
            .line_height(px(look.item_height))
            .font_weight(look.text_weight)
            .when_some(look.bar, |this, bar| {
                this.p(px(bar.padding))
                    .rounded(px(bar.radius))
                    .bg(bar.background)
            });
        root.style().refine(&self.style);

        let last = self.items.len().saturating_sub(1);
        let id = Arc::new(self.id);
        let mut parts = Vec::new();
        for (index, item) in self.items.into_iter().enumerate() {
            if index > 0 {
                parts.push(separator(&look));
            }
            let id = ElementId::NamedChild(id.clone(), index.to_string().into());
            parts.push(step(id, index, item, index == last, &look, window, cx));
        }
        root.children(parts)
    }
}

fn separator(look: &BreadcrumbLook) -> AnyElement {
    let base = div()
        .flex_shrink_0()
        .px(px(look.separator_padding))
        .text_color(look.separator_color);
    match look.separator {
        Separator::Chevron(shape, size) => base
            .child(
                svg()
                    .data(shape)
                    .size(px(size))
                    .text_color(look.separator_color),
            )
            .into_any_element(),
        // Regular, though the names beside it are bold.
        Separator::Slash => base
            .font_weight(FontWeight::NORMAL)
            .child("/")
            .into_any_element(),
    }
}

/// One item: a link, or text alone if it is the current one, disabled or leads nowhere.
fn step(
    id: ElementId,
    index: usize,
    item: BreadcrumbItem,
    current: bool,
    look: &BreadcrumbLook,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let selector = move || format!("native-skin-breadcrumb-item-{index}");
    let states = look.link;
    let rest = if item.disabled {
        states.disabled
    } else if current {
        look::ItemPaint {
            text: look.current,
            ..states.rest
        }
    } else {
        states.rest
    };
    let focus_handle = window
        .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    let handler = item.on_click.filter(|_| !current && !item.disabled);
    let Some(handler) = handler else {
        // A link that was just followed is now the current page. Keep its focus in the
        // dispatch tree, or the next Tab would start from the beginning of the window.
        let focused = focus_handle.is_focused(window);
        return div()
            .id(id)
            .debug_selector(selector)
            .role(Role::ListItem)
            .aria_label(item.label.clone())
            .flex()
            .items_center()
            .flex_shrink_0()
            .h(px(look.item_height))
            .px(px(look.item_padding))
            .text_color(rest.text)
            .when(focused, |this| {
                this.track_focus(&focus_handle.tab_stop(false))
            })
            .child(item.label)
            .a11y_disabled(item.disabled)
            .into_any_element();
    };
    // Like the systems, show the ring only to those who move with the keyboard.
    let ring = focus_handle.is_focused(window) && window.last_input_was_keyboard();
    BaseButton::new(id)
        .role(Role::Link)
        .track_focus(&focus_handle)
        .accessibility_label(item.label.clone())
        .debug_selector(selector)
        .relative()
        .flex()
        .items_center()
        .flex_shrink_0()
        .cursor_default()
        .h(px(look.item_height))
        .px(px(look.item_padding))
        .rounded(px(look.item_radius))
        .text_color(rest.text)
        .bg(rest.background)
        .hover(|style| {
            style
                .text_color(states.hover.text)
                .bg(states.hover.background)
        })
        .active(|style| {
            style
                .text_color(states.pressed.text)
                .bg(states.pressed.background)
        })
        .on_click(move |event, window, cx| handler(event, window, cx))
        .child(item.label)
        .children(
            ring.then(|| focus_rings(look.item_radius, 0., look.focus))
                .into_iter()
                .flatten(),
        )
        .into_any_element()
}
