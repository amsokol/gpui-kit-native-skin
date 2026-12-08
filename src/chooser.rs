//! What [`crate::Sidebar`] and [`crate::ListBox`] share: [`gpui::base::Tree`] behaves for
//! a column of items with one of them chosen.

use std::rc::Rc;

use gpui::base::actions::{SelectDown, SelectUp};
use gpui::base::{TreeItem, TreeState};
use gpui::prelude::*;
use gpui::{App, Context, ElementId, Entity, ScrollStrategy, SharedString, Subscription, Window};

use crate::look::FocusRing;

pub(crate) type ChangeHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
/// Tells the application that the item at this position was chosen.
pub(crate) type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// Tells `on_change` the value that is at the chosen position among `values`.
pub(crate) fn choose<T: 'static>(values: Vec<T>, on_change: Option<ChangeHandler<T>>) -> Choose {
    Rc::new(move |index, window, cx| {
        if let Some((handler, value)) = on_change.as_ref().zip(values.get(index)) {
            handler(value, window, cx);
        }
    })
}

/// What such a control keeps between two frames.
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

/// The tree of the control with this id, holding the items named by `labels` with the one
/// at `selected` chosen. `choose` is called when the user chooses another.
pub(crate) fn tree(
    id: ElementId,
    labels: Vec<SharedString>,
    selected: Option<usize>,
    choose: Choose,
    window: &mut Window,
    cx: &mut App,
) -> Entity<TreeState> {
    let state = window.use_keyed_state(id, cx, State::new);
    state.update(cx, |state, cx| {
        state.choose = choose;
        state.sync(labels, selected, cx);
        state.tree.clone()
    })
}

/// The keyboard's focus ring in a column of rows: around the chosen row, or, with none
/// chosen, around the first, as GTK and `WinUI` draw it.
#[derive(Clone, Copy)]
pub(crate) struct RowRing {
    look: FocusRing,
    nothing_chosen: bool,
}

impl RowRing {
    /// The ring that looks as `look` over the rows of `tree`.
    pub(crate) fn new(look: FocusRing, tree: &Entity<TreeState>, cx: &App) -> Self {
        Self {
            look,
            nothing_chosen: tree.read(cx).selected_index().is_none(),
        }
    }

    /// The ring of the row at `index`, if it has one.
    pub(crate) fn at(self, index: usize, chosen: bool) -> Option<FocusRing> {
        (chosen || (self.nothing_chosen && index == 0)).then_some(self.look)
    }
}

/// Does with the arrows what the systems' lists do and the tree does not: they stop at the
/// ends, where the tree goes round, and with nothing chosen Down chooses the first item,
/// where the tree chooses the second. `element` holds the tree, which has `count` items.
pub(crate) fn arrows<E: InteractiveElement>(
    element: E,
    tree: &Entity<TreeState>,
    count: usize,
) -> E {
    let (up, down) = (tree.clone(), tree.clone());
    element
        .capture_action(move |_: &SelectUp, _, cx| {
            if up.read(cx).selected_index() == Some(0) {
                cx.stop_propagation();
            }
        })
        .capture_action(move |_: &SelectDown, _, cx| {
            match down.read(cx).selected_index() {
                None if count > 0 => down.update(cx, |tree, cx| {
                    tree.set_selected_index(Some(0), cx);
                    tree.scroll_to_item(0, ScrollStrategy::Top);
                }),
                Some(index) if index + 1 == count => {}
                _ => return,
            }
            cx.stop_propagation();
        })
}
