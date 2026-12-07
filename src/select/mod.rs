//! A choice of one option from a list: [`gpui::base::Select`] and [`gpui::base::Popup`]
//! behave, this module draws.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::actions::{Confirm, SelectDown, SelectUp};
use gpui::base::input::{InputEvent, InputState};
use gpui::base::{DeferredPopover, ElementExt as _, GlobalState, Popup, Select as BaseSelect};
use gpui::component::{Icon, Sizable as _};
use gpui::prelude::*;
use gpui::{
    Anchor, AnyElement, App, Bounds, Div, ElementId, Entity, FocusHandle, Focusable as _, Global,
    MouseButton, MouseDownEvent, Pixels, Role, ScrollHandle, SharedString, Stateful,
    StyleRefinement, Subscription, Window, div, px, svg,
};

use self::look::{
    Placement, SearchLook, TriggerLook, menu_offset, placement, search_look, trigger_look,
};
use crate::Skin;
use crate::draw::{GROUP, edge_line, focus_rings, palette, surface};
use crate::input::field::{Field, Shape};
use crate::input::look::input_look;
use crate::menu::list::{OnOption, OptionList, Scrolling, containing, step};
use crate::menu::look::{MenuLook, menu_look};
use crate::menu::panel;
use crate::scroll::look::scrollbar_look;
use crate::skin::text_size;

type ChangeHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

/// The magnifier before the text of a search, on a grid of 14 px.
const MAGNIFIER: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 14 14">
<path d="M9.5 9.5 12.5 12.5M10.5 6A4.5 4.5 0 1 1 1.5 6 4.5 4.5 0 0 1 10.5 6Z" fill="none"
stroke="currentColor" stroke-width="1.5" stroke-linecap="round"/></svg>"#;

/// The words of selects with a search, and of comboboxes: English unless the
/// application sets its own with [`set_select_labels`].
///
/// ```no_run
/// use gpui_kit_native_skin::{SelectLabels, set_select_labels};
///
/// # fn translate(cx: &mut gpui::App) {
/// let mut labels = SelectLabels::default();
/// labels.search = "Rechercher".into();
/// set_select_labels(cx, labels);
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct SelectLabels {
    /// The placeholder of the field of a search, and its name to a screen reader.
    pub search: SharedString,
    /// What the list says when the search finds no option.
    pub no_results: SharedString,
    /// What a screen reader calls the button of a combobox.
    pub show_options: SharedString,
}

impl Default for SelectLabels {
    fn default() -> Self {
        Self {
            search: "Search".into(),
            no_results: "No Results".into(),
            show_options: "Show Options".into(),
        }
    }
}

impl Global for SelectLabels {}

/// Sets the words of all selects with a search and of all comboboxes.
pub fn set_select_labels(cx: &mut App, labels: SelectLabels) {
    cx.set_global(labels);
    cx.refresh_windows();
}

/// The words in use.
pub(crate) fn labels(cx: &App) -> SelectLabels {
    cx.try_global::<SelectLabels>().cloned().unwrap_or_default()
}

/// A select that looks like the system's: macOS's pop-up button, Windows' combo box,
/// GNOME's drop-down.
///
/// The application owns the chosen value: it gives it with [`Select::selected`] and
/// takes the new one in [`Select::on_change`]. The list does not scroll, so keep it
/// short, or give it a search with [`Select::searchable`].
///
/// [`Styled`] methods apply on top of the skin's look of the closed select.
#[derive(IntoElement)]
pub struct Select<T: Clone + PartialEq + 'static> {
    id: ElementId,
    options: Vec<(T, SharedString)>,
    selected: Option<T>,
    disabled: bool,
    searchable: bool,
    skin: Option<Skin>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler<T>>,
    style: StyleRefinement,
}

impl<T: Clone + PartialEq + 'static> Select<T> {
    /// A select with this id, empty until it gets options.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            options: Vec::new(),
            selected: None,
            disabled: false,
            searchable: false,
            skin: None,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the values to choose from, each with the text that names it.
    #[must_use]
    pub fn options<L: Into<SharedString>>(
        mut self,
        options: impl IntoIterator<Item = (T, L)>,
    ) -> Self {
        self.options = options
            .into_iter()
            .map(|(value, label)| (value, label.into()))
            .collect();
        self
    }

    /// Sets the chosen value. One that no option has shows an empty select.
    #[must_use]
    pub fn selected(mut self, value: T) -> Self {
        self.selected = Some(value);
        self
    }

    /// Whether the select ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the list has a field on top that narrows it to the options with the typed
    /// text in them. Such a list opens below the select, as GNOME's drop-down with a
    /// search does, and scrolls once it is long.
    #[must_use]
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// Gives this select a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the name a screen reader announces: what is being chosen.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Calls `handler` with the value chosen, when it differs from the one before.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&T, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    fn selected_index(&self) -> Option<usize> {
        let selected = self.selected.as_ref()?;
        self.options.iter().position(|(value, _)| value == selected)
    }

    /// The list to draw while it is open, with the field of `search` if it has one.
    fn list(
        &self,
        menu: MenuLook,
        state: &Entity<State>,
        search: Option<&Entity<InputState>>,
        window: &mut Window,
        cx: &mut App,
    ) -> List {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let labels: Vec<SharedString> = self
            .options
            .iter()
            .map(|(_, label)| label.clone())
            .collect();
        let shown = match search {
            Some(input) => containing(&labels, &input.read(cx).value()),
            None => (0..labels.len()).collect(),
        };
        let current = state.read(cx);
        let (focus, highlighted, scroll, min_width) = (
            current.list_focus.clone(),
            current.highlighted,
            current.scroll.clone(),
            current.trigger_bounds.size.width,
        );
        let search = search.map(|input| Searched {
            look: search_look(skin),
            field: search_field(input, skin, window, cx),
            scrolling: Scrolling {
                handle: scroll,
                height: search_look(skin).list_height,
                bar: scrollbar_look(skin, palette(cx)),
            },
            no_results: self::labels(cx).no_results,
        });
        List {
            menu,
            state: state.clone(),
            focus,
            labels,
            shown,
            chosen: self.selected_index(),
            highlighted,
            min_width,
            choose: self.choose(state),
            search,
        }
    }

    fn choose(&self, state: &Entity<State>) -> OnOption {
        let state = state.clone();
        let current = self.selected_index();
        let values: Vec<T> = self
            .options
            .iter()
            .map(|(value, _)| value.clone())
            .collect();
        let on_change = self.on_change.clone();
        Rc::new(move |index, window, cx| {
            close(&state, window, cx);
            if current == Some(index) {
                return;
            }
            if let Some((handler, value)) = on_change.as_ref().zip(values.get(index)) {
                handler(value, window, cx);
            }
        })
    }
}

impl<T: Clone + PartialEq + 'static> Styled for Select<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a select keeps between two frames.
struct State {
    /// Held while the list is open, which tells Base that a popup is up.
    open: Option<DeferredPopover>,
    /// The option under the keyboard or the pointer; none after the search changed,
    /// which highlights the first it finds.
    highlighted: Option<usize>,
    trigger_focus: FocusHandle,
    /// The panel's, and the field of its search is inside it.
    list_focus: FocusHandle,
    trigger_bounds: Bounds<Pixels>,
    scroll: ScrollHandle,
    search: Option<Search>,
    _list_focus_out: Subscription,
    _list_tab: Subscription,
}

/// The text of a search.
struct Search {
    input: Entity<InputState>,
    _changes: Subscription,
}

impl State {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let list_focus = cx.focus_handle();
        // The focus moving elsewhere, with Tab for one, closes the list.
        let list_focus_out = cx.on_focus_out(&list_focus, window, |state, _, _, cx| {
            state.open = None;
            cx.notify();
        });
        // The list is drawn deferred, so its place in the Tab order is the window's
        // end. Before Tab moves the focus, close the list: the focus is then on the
        // trigger, and goes on to the select's neighbor.
        let state = cx.weak_entity();
        let list_tab = cx.intercept_keystrokes(move |event, window, cx| {
            let keystroke = &event.keystroke;
            let modifiers = keystroke.modifiers;
            if keystroke.key != "tab" || modifiers.control || modifiers.alt || modifiers.platform {
                return;
            }
            if let Some(state) = state.upgrade()
                && state.read(cx).open.is_some()
                && state.read(cx).list_focus.contains_focused(window, cx)
            {
                close(&state, window, cx);
            }
        });
        Self {
            open: None,
            highlighted: None,
            trigger_focus: cx.focus_handle(),
            list_focus,
            trigger_bounds: Bounds::default(),
            scroll: ScrollHandle::new(),
            search: None,
            _list_focus_out: list_focus_out,
            _list_tab: list_tab,
        }
    }

    /// Moves the highlight to the next option shown, or to the one before, and keeps it
    /// in view.
    fn walk(&mut self, shown: &[usize], down: bool, cx: &mut Context<Self>) {
        self.highlighted = step(shown, under_the_keys(self.highlighted, shown), down);
        let at = self
            .highlighted
            .and_then(|to| shown.iter().position(|&index| index == to));
        if let Some(at) = at {
            self.scroll.scroll_to_item(at);
        }
        cx.notify();
    }

    /// The text of the search, made the first time it is asked for.
    fn search(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        self.search
            .get_or_insert_with(|| {
                let input = cx.new(|cx| InputState::new(window, cx));
                let changes = cx.subscribe_in(&input, window, |state, _, event, _, cx| {
                    if matches!(event, InputEvent::Change) {
                        state.highlighted = None;
                        state.scroll.scroll_to_item(0);
                        cx.notify();
                    }
                });
                Search {
                    input,
                    _changes: changes,
                }
            })
            .input
            .clone()
    }
}

/// The option under the keyboard: the highlighted one while it is among those shown,
/// else the first of them.
fn under_the_keys(highlighted: Option<usize>, shown: &[usize]) -> Option<usize> {
    highlighted
        .filter(|index| shown.contains(index))
        .or_else(|| shown.first().copied())
}

/// Opens the list with the option at `highlighted` under the keyboard, and with an empty
/// search.
fn open(state: &Entity<State>, highlighted: usize, window: &mut Window, cx: &mut App) {
    let token = GlobalState::register_deferred_popover(cx);
    let (list_focus, search) = state.update(cx, |state, cx| {
        state.open = Some(token);
        state.highlighted = Some(highlighted);
        state.scroll.scroll_to_item(highlighted);
        cx.notify();
        let search = state.search.as_ref().map(|search| search.input.clone());
        (state.list_focus.clone(), search)
    });
    if let Some(search) = search {
        search.update(cx, |search, cx| {
            search.set_value("", window, cx);
            search.focus(window, cx);
        });
    } else {
        list_focus.focus(window, cx);
    }
}

/// Closes the list and gives the focus back to the trigger.
fn close(state: &Entity<State>, window: &mut Window, cx: &mut App) {
    let trigger_focus = state.update(cx, |state, cx| {
        state.open = None;
        cx.notify();
        state.trigger_focus.clone()
    });
    trigger_focus.focus(window, cx);
}

impl<T: Clone + PartialEq + 'static> RenderOnce for Select<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut trigger = trigger_look(skin, palette(cx));
        trigger.face.metrics.text_size = text_size(skin, trigger.face.metrics.text_size, cx);
        let mut menu = menu_look(skin, palette(cx));
        menu.text_size = text_size(skin, menu.text_size, cx);
        let state = window.use_keyed_state(self.id.clone(), cx, State::new);
        let search = self
            .searchable
            .then(|| state.update(cx, |state, cx| state.search(window, cx)));
        let (is_open, trigger_focus, list_focus) = {
            let state = state.read(cx);
            (
                state.open.is_some(),
                state.trigger_focus.clone(),
                state.list_focus.clone(),
            )
        };
        let disabled = self.disabled;
        let is_open = is_open && !disabled;
        let chosen = self.selected_index();
        let label = chosen
            .and_then(|index| self.options.get(index))
            .map_or_default(|(_, label)| label.clone());

        let ring = !disabled
            && !is_open
            && trigger_focus.is_focused(window)
            && window.last_input_was_keyboard();

        let placement = if self.searchable {
            Placement::Below(search_look(skin).gap)
        } else {
            placement(skin)
        };
        let offset = menu_offset(
            placement,
            &menu,
            trigger.face.metrics.height,
            u16::try_from(chosen.unwrap_or(0)).unwrap_or(u16::MAX),
        );
        let face = face(&trigger, label.clone(), is_open, disabled, ring)
            .style_with(&self.style)
            .when(!disabled, |this| {
                let state = state.clone();
                this.on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    // The focus goes where this says, and a title bar under the select
                    // does not start to move the window.
                    window.prevent_default();
                    cx.stop_propagation();
                    if state.read(cx).open.is_some() {
                        close(&state, window, cx);
                    } else {
                        open(&state, chosen.unwrap_or(0), window, cx);
                    }
                })
            })
            .on_prepaint({
                let state = state.clone();
                move |bounds, _, cx| {
                    state.update(cx, |state, _| state.trigger_bounds = bounds);
                }
            });

        // The field of the search has the focus in the list; without one the list does.
        let content_focus = search
            .as_ref()
            .map_or_else(|| list_focus.clone(), |input| input.focus_handle(cx));
        let content = is_open.then(|| {
            self.list(menu, &state, search.as_ref(), window, cx)
                .render()
        });
        let popup = Popup::new("popup", face)
            .anchor(Anchor::TopLeft)
            .offset(px(offset))
            .when_some(content, Popup::content);

        BaseSelect::new(self.id)
            .open(is_open)
            .disabled(disabled)
            .focus_handle(&trigger_focus)
            .content_focus_handle(&content_focus)
            .accessibility_value(label)
            .when_some(self.accessibility_label, BaseSelect::accessibility_label)
            .on_open_change(move |opening, window, cx| {
                if opening {
                    open(&state, chosen.unwrap_or(0), window, cx);
                } else {
                    close(&state, window, cx);
                }
            })
            .flex_shrink_0()
            .child(popup)
    }
}

/// The field of a search, with a magnifier before its text.
fn search_field(
    input: &Entity<InputState>,
    skin: Skin,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let words = labels(cx);
    if input.read(cx).presentation().placeholder() != &words.search {
        input.update(cx, |input, cx| {
            input.set_placeholder(words.search.clone(), window, cx);
        });
    }
    let mut look = input_look(skin, palette(cx));
    look.text_size = text_size(skin, look.text_size, cx);
    // After the magnifier and its margins.
    look.padding_left = 28.;
    let color = look.rest.placeholder;
    let top = (look.height - 14.) / 2.;
    let field = Field {
        state: input.clone(),
        shape: Shape::Line,
        disabled: false,
        skin,
        look,
        tooltip: None,
        aria_label: Some(words.search),
        style: StyleRefinement::default(),
        trailing: Vec::new(),
    }
    .render(window, cx);
    div()
        .relative()
        .child(field)
        .child(
            svg()
                .data(MAGNIFIER)
                .absolute()
                .left(px(8.))
                .top(px(top))
                .size(px(14.))
                .text_color(color),
        )
        .into_any_element()
}

/// The closed select: the chosen label and the arrow.
fn face(
    trigger: &TriggerLook,
    label: SharedString,
    is_open: bool,
    disabled: bool,
    ring: bool,
) -> Stateful<Div> {
    let look = trigger.face;
    let metrics = look.metrics;
    // While its list is open, the select stays pressed.
    let paint = if disabled {
        look.disabled
    } else if is_open {
        look.pressed
    } else {
        look.rest
    };
    div()
        .id("trigger")
        .debug_selector(|| TRIGGER_SELECTOR.to_owned())
        .group(GROUP)
        .relative()
        .flex()
        .items_center()
        .justify_between()
        .cursor_default()
        .whitespace_nowrap()
        .line_height(gpui::relative(1.))
        .h(px(metrics.height))
        .min_w(px(trigger.min_width))
        .pl(px(trigger.padding_left))
        .pr(px(trigger.padding_right))
        .gap(px(trigger.gap))
        .map(|this| surface(this, &look, paint, disabled))
        .when(!disabled && !is_open, |this| {
            this.hover(|style| {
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
            })
        })
        .child(label)
        .child(
            Icon::new(trigger.arrow.clone())
                .with_size(px(trigger.arrow_size))
                .when_some(trigger.arrow_color, Styled::text_color),
        )
        .children(
            look.edge
                .filter(|_| !disabled && !is_open)
                .map(|(side, color)| edge_line(metrics, side, color)),
        )
        .children(
            ring.then(|| focus_rings(metrics.radius, metrics.border, look.focus))
                .into_iter()
                .flatten(),
        )
}

/// Applies the application's own style on top of the skin's.
trait StyleWith: Styled + Sized {
    fn style_with(mut self, own: &StyleRefinement) -> Self {
        gpui::Refineable::refine(self.style(), own);
        self
    }
}

impl StyleWith for Stateful<Div> {}

/// The open list.
struct List {
    menu: MenuLook,
    state: Entity<State>,
    focus: FocusHandle,
    labels: Vec<SharedString>,
    /// The options that the search, if any, lets through.
    shown: Vec<usize>,
    chosen: Option<usize>,
    highlighted: Option<usize>,
    min_width: Pixels,
    choose: OnOption,
    search: Option<Searched>,
}

/// What a list with a search has besides its options.
struct Searched {
    look: SearchLook,
    field: AnyElement,
    scrolling: Scrolling,
    no_results: SharedString,
}

impl List {
    fn render(self) -> Stateful<Div> {
        let Self {
            menu,
            state,
            focus,
            labels,
            shown,
            chosen,
            highlighted,
            min_width,
            choose,
            search,
        } = self;
        let current = under_the_keys(highlighted, &shown);
        // From the state, so that two keys in one frame take two steps.
        let walk = {
            let state = state.clone();
            let shown = shown.clone();
            move |down: bool, cx: &mut App| {
                state.update(cx, |state, cx| state.walk(&shown, down, cx));
            }
        };
        let up = walk.clone();
        let confirm = {
            let state = state.clone();
            let shown = shown.clone();
            let choose = choose.clone();
            move |_: &Confirm, window: &mut Window, cx: &mut App| {
                let to = under_the_keys(state.read(cx).highlighted, &shown);
                if let Some(index) = to {
                    choose(index, window, cx);
                }
            }
        };
        let hover: OnOption = {
            let state = state.clone();
            Rc::new(move |index, _, cx| {
                state.update(cx, |state, cx| {
                    state.highlighted = Some(index);
                    cx.notify();
                });
            })
        };
        let min_width = search
            .as_ref()
            .map_or(min_width, |search| min_width.max(px(search.look.min_width)));

        let panel = panel("list", &menu, min_width)
            .role(Role::ListBox)
            .track_focus(&focus)
            .on_action(move |_: &SelectUp, _, cx| up(false, cx))
            .on_action(move |_: &SelectDown, _, cx| walk(true, cx))
            .on_action(confirm)
            .on_mouse_down(MouseButton::Left, |_, window, cx| {
                // The list keeps the focus, and what is under it gets nothing.
                window.prevent_default();
                cx.stop_propagation();
            })
            .on_mouse_down_out(move |event: &MouseDownEvent, window, cx| {
                // A press on the trigger is its own to handle: it closes the list.
                if !state.read(cx).trigger_bounds.contains(&event.position) {
                    close(&state, window, cx);
                }
            });
        let options = OptionList {
            menu: &menu,
            labels: &labels,
            shown: &shown,
            chosen,
            highlighted: current,
            on_hover: hover,
            on_choose: choose,
        };
        let Some(Searched {
            look,
            field,
            scrolling,
            no_results,
        }) = search
        else {
            return options.fill(panel, None);
        };
        let panel = panel.child(div().flex_none().pb(px(look.field_gap)).child(field));
        if shown.is_empty() {
            return panel.child(no_results_row(&menu, no_results));
        }
        options.fill(panel, Some(scrolling))
    }
}

/// What stands in the list when the search finds no option.
fn no_results_row(menu: &MenuLook, words: SharedString) -> Div {
    div()
        .debug_selector(|| NO_RESULTS_SELECTOR.to_owned())
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .h(px(menu.row_height))
        .text_color(menu.row.foreground.opacity(0.55))
        .child(words)
}

/// How tests find the closed select and the words for a search that finds nothing.
const TRIGGER_SELECTOR: &str = "native-skin-select";
const NO_RESULTS_SELECTOR: &str = "native-skin-no-results";
