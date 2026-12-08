//! A list of places to go to, one of them current: [`gpui::base::Tree`] behaves, this
//! module draws.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::Tree;
use gpui::prelude::*;
use gpui::{
    App, Div, ElementId, Focusable as _, Role, SharedString, Stateful, StyleRefinement, Window,
    div, px,
};

use self::look::{ItemStates, SidebarLook, sidebar_look};
use crate::Skin;
use crate::chooser::{self, ChangeHandler, RowRing};
use crate::draw::{focus_rings, palette};
use crate::look::{Metrics, look};
use crate::skin::text_size;

/// A sidebar that looks like the system's: macOS's source list, the pane of Windows'
/// `NavigationView`, GNOME's navigation sidebar.
///
/// The application owns the current item: it gives it with [`Sidebar::selected`] and
/// takes the new one in [`Sidebar::on_change`]. The sidebar fills the height it is
/// given and scrolls; give it a width.
///
/// [`Styled`] methods apply on top of the skin's look of the whole sidebar.
#[derive(IntoElement)]
pub struct Sidebar<T: Clone + PartialEq + 'static> {
    id: ElementId,
    items: Vec<(T, SharedString)>,
    selected: Option<T>,
    skin: Option<Skin>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler<T>>,
    style: StyleRefinement,
}

impl<T: Clone + PartialEq + 'static> Sidebar<T> {
    /// A sidebar with this id, empty until it gets items.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: None,
            skin: None,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the places to go to, each with the text that names it.
    #[must_use]
    pub fn items<L: Into<SharedString>>(mut self, items: impl IntoIterator<Item = (T, L)>) -> Self {
        self.items = items
            .into_iter()
            .map(|(value, label)| (value, label.into()))
            .collect();
        self
    }

    /// Sets the current item. A value that no item has marks none.
    #[must_use]
    pub fn selected(mut self, value: T) -> Self {
        self.selected = Some(value);
        self
    }

    /// Gives this sidebar a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the name a screen reader announces.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Calls `handler` with the value of an item chosen by the pointer or the keyboard,
    /// when it differs from the one before.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&T, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl<T: Clone + PartialEq + 'static> Styled for Sidebar<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl<T: Clone + PartialEq + 'static> RenderOnce for Sidebar<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut sidebar = sidebar_look(skin, palette(cx));
        sidebar.text_size = text_size(skin, sidebar.text_size, cx);
        let labels: Vec<SharedString> = self.items.iter().map(|(_, label)| label.clone()).collect();
        let selected = self
            .selected
            .as_ref()
            .and_then(|selected| self.items.iter().position(|(value, _)| value == selected));
        let values = self.items.iter().map(|(value, _)| value.clone()).collect();
        let choose = chooser::choose(values, self.on_change);
        let count = self.items.len();
        let tree = chooser::tree(self.id.clone(), labels, selected, choose, window, cx);

        // The tree's focus is no tab stop of its own. Said here, it holds for every
        // clone of the handle, the one the tree tracks too.
        let focus = tree.focus_handle(cx).tab_stop(true);
        let ring = focus.is_focused(window) && window.last_input_was_keyboard();
        let mut container = div()
            .id(self.id)
            .debug_selector(|| SIDEBAR_SELECTOR.to_owned())
            .role(Role::Navigation)
            .when_some(self.accessibility_label, |this, label| {
                this.aria_label(label)
            })
            .h_full()
            .flex_shrink_0()
            .bg(sidebar.background)
            .when_some(sidebar.separator, |this, color| {
                this.border_r_1().border_color(color)
            })
            .text_size(px(sidebar.text_size))
            .line_height(gpui::relative(1.25))
            .whitespace_nowrap()
            .cursor_default();
        gpui::Refineable::refine(container.style(), &self.style);
        let container = chooser::arrows(container, &tree, count);

        let rows = Rows {
            look: sidebar,
            ring: ring.then(|| RowRing::new(sidebar.focus, &tree, cx)),
            metrics: look(skin, false, palette(cx)).metrics,
        };
        container.child(
            Tree::new(&tree)
                .size_full()
                // The list clips to its edges: padding inside them leaves room for the
                // focus ring of the first and the last item.
                .list_style(
                    StyleRefinement::default()
                        .size_full()
                        .py(px(sidebar.padding_y)),
                )
                .item(move |index, entry, entry_state, _, _| {
                    rows.row(index, entry.item().label.clone(), entry_state.is_selected())
                        .into_any_element()
                }),
        )
    }
}

/// How the rows of one frame are drawn.
struct Rows {
    look: SidebarLook,
    /// When the keyboard moved the focus to the sidebar.
    ring: Option<RowRing>,
    /// Of a button of the skin, whose shape the focus ring starts from.
    metrics: Metrics,
}

impl Rows {
    /// One item's row, with half of the spacing above it and half below.
    fn row(&self, index: usize, label: SharedString, chosen: bool) -> Div {
        let look = &self.look;
        let states: ItemStates = if chosen { look.chosen } else { look.item };
        let metrics = Metrics {
            radius: look.row_radius,
            border: 0.,
            ..self.metrics
        };
        let row: Stateful<Div> = div()
            .id("row")
            .debug_selector(|| format!("{ITEM_SELECTOR}-{index}"))
            .relative()
            .flex()
            .items_center()
            .h(px(look.row_height))
            .px(px(look.row_padding))
            .rounded(px(look.row_radius))
            .overflow_hidden()
            .bg(states.rest.background)
            .text_color(states.rest.foreground)
            .hover(|style| {
                style
                    .bg(states.hover.background)
                    .text_color(states.hover.foreground)
            })
            .active(|style| {
                style
                    .bg(states.pressed.background)
                    .text_color(states.pressed.foreground)
            })
            .child(div().overflow_hidden().text_ellipsis().child(label))
            .when_some(look.pill.filter(|_| chosen), |this, color| {
                this.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px((look.row_height - 16.) / 2.))
                        .w(px(3.))
                        .h(px(16.))
                        .rounded(px(2.))
                        .bg(color),
                )
            });
        // The ring goes outside the row, which clips its own content.
        div()
            .w_full()
            .px(px(look.row_margin))
            .py(px(look.row_spacing / 2.))
            .child(
                div().relative().child(row).children(
                    self.ring
                        .and_then(|ring| ring.at(index, chosen))
                        .map(|ring| focus_rings(metrics.radius, metrics.border, ring))
                        .into_iter()
                        .flatten(),
                ),
            )
    }
}

/// How tests find the sidebar and its items.
const SIDEBAR_SELECTOR: &str = "native-skin-sidebar";
const ITEM_SELECTOR: &str = "native-skin-sidebar-item";
