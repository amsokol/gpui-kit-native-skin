//! A list of places to go to, one of them current: [`gpui::base::Tree`] behaves, this
//! module draws.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::actions::{SelectDown, SelectUp};
use gpui::base::{Tree, TreeItem, TreeState};
use gpui::prelude::*;
use gpui::{
    App, Context, Div, ElementId, Entity, Focusable as _, Role, SharedString, Stateful,
    StyleRefinement, Subscription, Window, div, px,
};

use self::look::{ItemStates, SidebarLook, sidebar_look};
use crate::Skin;
use crate::draw::{focus_rings, palette};
use crate::look::{Metrics, look};
use crate::skin::text_size;

type ChangeHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
/// Tells the application that the item at this position was chosen.
type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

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

    fn choose(&self) -> Choose {
        let values: Vec<T> = self.items.iter().map(|(value, _)| value.clone()).collect();
        let on_change = self.on_change.clone();
        Rc::new(move |index, window, cx| {
            if let Some((handler, value)) = on_change.as_ref().zip(values.get(index)) {
                handler(value, window, cx);
            }
        })
    }
}

impl<T: Clone + PartialEq + 'static> Styled for Sidebar<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a sidebar keeps between two frames.
struct State {
    tree: Entity<TreeState>,
    labels: Vec<SharedString>,
    /// The application's current item, to tell its changes from the user's.
    selected: Option<usize>,
    choose: Choose,
    _chosen: Subscription,
}

impl State {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tree = cx.new(|cx| TreeState::new(cx));
        let chosen = cx.observe_in(&tree, window, |state, tree, window, cx| {
            let index = tree.read(cx).selected_index();
            if let Some(index) = index.filter(|_| index != state.selected) {
                // The handler may read or change this entity's owner.
                let choose = state.choose.clone();
                window.defer(cx, move |window, cx| choose(index, window, cx));
            }
        });
        Self {
            tree,
            labels: Vec::new(),
            selected: None,
            choose: Rc::new(|_, _, _| {}),
            _chosen: chosen,
        }
    }

    /// Brings the tree up to what the application gives.
    fn sync(&mut self, labels: Vec<SharedString>, selected: Option<usize>, cx: &mut Context<Self>) {
        self.selected = selected;
        if self.labels != labels {
            let items: Vec<TreeItem> = labels
                .iter()
                .enumerate()
                .map(|(index, label)| TreeItem::new(index.to_string(), label.clone()))
                .collect();
            self.tree.update(cx, |tree, cx| tree.set_items(items, cx));
            self.labels = labels;
        }
        if self.tree.read(cx).selected_index() != selected {
            self.tree
                .update(cx, |tree, cx| tree.set_selected_index(selected, cx));
        }
    }
}

impl<T: Clone + PartialEq + 'static> RenderOnce for Sidebar<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut sidebar = sidebar_look(skin, palette(cx));
        sidebar.text_size = text_size(skin, sidebar.text_size, cx);
        let state = window.use_keyed_state(self.id.clone(), cx, State::new);
        let labels: Vec<SharedString> = self.items.iter().map(|(_, label)| label.clone()).collect();
        let selected = self
            .selected
            .as_ref()
            .and_then(|selected| self.items.iter().position(|(value, _)| value == selected));
        let choose = self.choose();
        let last = self.items.len().checked_sub(1);
        let tree = state.update(cx, |state, cx| {
            state.choose = choose;
            state.sync(labels, selected, cx);
            state.tree.clone()
        });

        // The tree's focus is no tab stop of its own. Said here, it holds for every
        // clone of the handle, the one the tree tracks too.
        let focus = tree.focus_handle(cx).tab_stop(true);
        let focused = focus.is_focused(window);
        let ring = focused && window.last_input_was_keyboard();
        // The tree goes round at its ends; the systems' sidebars stop there.
        let stop_at = |end: Option<usize>| {
            let tree = tree.clone();
            move |cx: &mut App| {
                if end.is_some() && tree.read(cx).selected_index() == end {
                    cx.stop_propagation();
                }
            }
        };
        let stop_up = stop_at(Some(0));
        let stop_down = stop_at(last);

        let mut container = div()
            .id(self.id)
            .debug_selector(|| SIDEBAR_SELECTOR.to_owned())
            .role(Role::Navigation)
            .when_some(self.accessibility_label, |this, label| {
                this.aria_label(label)
            })
            .capture_action(move |_: &SelectUp, _, cx| stop_up(cx))
            .capture_action(move |_: &SelectDown, _, cx| stop_down(cx))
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

        let rows = Rows {
            look: sidebar,
            ring: sidebar.focus.filter(|_| ring),
            metrics: look(skin, false, palette(cx)).metrics,
            focused,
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
    ring: Option<crate::look::FocusRing>,
    /// Of a button of the skin, whose shape the focus ring starts from.
    metrics: Metrics,
    focused: bool,
}

impl Rows {
    /// One item's row, with half of the spacing above it and half below.
    fn row(&self, index: usize, label: SharedString, chosen: bool) -> Div {
        let look = &self.look;
        let states: ItemStates = match (chosen, self.focused) {
            (false, _) => look.item,
            (true, true) => look.chosen,
            (true, false) => look.chosen_unfocused,
        };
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
                        .filter(|_| chosen)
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
