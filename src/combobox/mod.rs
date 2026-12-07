//! A field with a list of values to choose from: [`gpui::base::Combobox`] and
//! [`gpui::base::Popup`] behave, the field is that of [`crate::Input`], this module draws
//! the button and keeps the list.
//!
//! Base's root is made for a button that opens a list. Over a field this module adds
//! what such a root leaves to the application: typing opens the list, and an Enter that
//! chooses nothing goes on past the combobox, where base would open the list.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::actions::{Confirm, SelectDown, SelectUp};
use gpui::base::input::{Enter, Escape, InputEvent, InputState};
use gpui::base::{
    Button as BaseButton, Combobox as BaseCombobox, DeferredPopover, ElementExt as _, GlobalState,
    Popup,
};
use gpui::prelude::*;
use gpui::{
    Anchor, AnyElement, App, Bounds, Div, ElementId, Entity, Focusable as _, MouseButton,
    MouseDownEvent, Pixels, Role, ScrollHandle, SharedString, Stateful, StyleRefinement,
    Subscription, Window, div, px, svg,
};

use self::look::{ComboboxLook, combobox_look, list_look};
use crate::Skin;
use crate::draw::{GROUP, palette};
use crate::input::field::{Field, Shape};
use crate::input::look::{InputLook, input_look};
use crate::menu::list::{OnOption, OptionList, Scrolling, containing, exact, starting, step};
use crate::menu::panel;
use crate::scroll::look::scrollbar_look;
use crate::select::labels;
use crate::skin::text_size;

/// How tests find the button that opens the list.
const BUTTON_SELECTOR: &str = "native-skin-combobox-button";

/// How the list of a [`Combobox`] follows what is typed. Case does not matter.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum ComboboxMatching {
    /// The list has only the options with the text in them, the first of them
    /// highlighted. It closes when none is left.
    #[default]
    Filter,
    /// The list has every option, and highlights the first that begins with the text, as
    /// the combo boxes of macOS and Windows do.
    Highlight,
}

/// A combo box that looks like the system's: a field to type any text in, and a button
/// that lists values for it.
///
/// The value is the text of an [`InputState`] that the application holds, so it can be
/// one that no option has. Choosing an option puts it in the field, which reports
/// `InputEvent::Change` as for typing:
///
/// ```no_run
/// use gpui::base::input::InputState;
/// use gpui::prelude::*;
/// use gpui::{App, Entity, Window};
/// use gpui_kit_native_skin::Combobox;
///
/// // Once, kept by the view.
/// fn state(window: &mut Window, cx: &mut App) -> Entity<InputState> {
///     cx.new(|cx| InputState::new(window, cx).placeholder("Font"))
/// }
///
/// // In `render`.
/// fn field(state: &Entity<InputState>) -> Combobox {
///     Combobox::new(state)
///         .options(["Arial", "Courier", "Garamond"])
///         .accessibility_label("Font")
/// }
/// ```
///
/// Typing, the button and the Up and Down keys open the list. While it is open, Enter
/// chooses the highlighted option and Escape closes the list; with it closed, both do
/// what they do in a field. The field has the menu of [`crate::Input`].
///
/// A combo box is as wide as its parent. [`Styled`] methods apply on top of the skin's
/// look.
#[derive(IntoElement)]
pub struct Combobox {
    state: Entity<InputState>,
    options: Vec<SharedString>,
    matching: ComboboxMatching,
    disabled: bool,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    style: StyleRefinement,
}

impl Combobox {
    /// A combo box that shows and edits `state`, with no options until it gets some. One
    /// state belongs to one field.
    #[must_use]
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            options: Vec::new(),
            matching: ComboboxMatching::default(),
            disabled: false,
            skin: None,
            tooltip: None,
            accessibility_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the values that the list offers.
    #[must_use]
    pub fn options<L: Into<SharedString>>(mut self, options: impl IntoIterator<Item = L>) -> Self {
        self.options = options.into_iter().map(Into::into).collect();
        self
    }

    /// Sets how the list follows what is typed: [`ComboboxMatching::Filter`] unless
    /// told otherwise.
    #[must_use]
    pub fn matching(mut self, matching: ComboboxMatching) -> Self {
        self.matching = matching;
        self
    }

    /// Whether the combo box ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this combo box a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the text shown while the pointer rests on the field.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the name a screen reader announces.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for Combobox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a combo box keeps between two frames.
struct State {
    /// What it was last drawn with, which typing is matched against.
    options: Rc<[SharedString]>,
    matching: ComboboxMatching,
    list: Option<Open>,
    scroll: ScrollHandle,
    /// Of the field.
    bounds: Bounds<Pixels>,
    /// The text that choosing an option has just put in the field.
    chosen: Option<SharedString>,
    /// Set while an Enter goes past the closed combo box.
    passing: bool,
    _input: Subscription,
}

/// The open list.
struct Open {
    /// Tells Base that a popup is up.
    _popover: DeferredPopover,
    /// Whether typing opened or changed it, which [`ComboboxMatching::Filter`] narrows.
    typed: bool,
    highlighted: Option<usize>,
}

impl State {
    fn new(input: &Entity<InputState>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let events = cx.subscribe_in(input, window, |state, input, event, window, cx| {
            match event {
                InputEvent::Change => {
                    let text = input.read(cx).value();
                    // The change that choosing made opens nothing, nor does one of
                    // the application's while the focus is elsewhere.
                    if state.chosen.take().as_ref() != Some(&text)
                        && input.focus_handle(cx).is_focused(window)
                    {
                        state.open(&text, true, cx);
                    }
                }
                // Elsewhere with the focus, the list closes.
                InputEvent::Blur => state.close(cx),
                _ => {}
            }
        });
        Self {
            options: Rc::from([]),
            matching: ComboboxMatching::default(),
            list: None,
            scroll: ScrollHandle::new(),
            bounds: Bounds::default(),
            chosen: None,
            passing: false,
            _input: events,
        }
    }

    /// Opens the list, or changes the open one, for a field that holds `text`.
    fn open(&mut self, text: &str, typed: bool, cx: &mut Context<Self>) {
        let (shown, highlighted) = view(&self.options, text, self.matching, typed);
        if shown.is_empty() {
            self.close(cx);
            return;
        }
        let at = highlighted.and_then(|to| shown.iter().position(|&index| index == to));
        self.scroll.scroll_to_item(at.unwrap_or(0));
        self.list = Some(Open {
            _popover: GlobalState::register_deferred_popover(cx),
            typed,
            highlighted,
        });
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        if self.list.take().is_some() {
            cx.notify();
        }
    }

    fn highlight(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(list) = &mut self.list {
            list.highlighted = Some(index);
            cx.notify();
        }
    }

    /// Moves the highlight to the next option, or to the one before.
    fn walk(&mut self, text: &str, down: bool, cx: &mut Context<Self>) {
        let Some(list) = &mut self.list else {
            return;
        };
        let (shown, _) = view(&self.options, text, self.matching, list.typed);
        list.highlighted = step(&shown, list.highlighted, down);
        let at = list
            .highlighted
            .and_then(|to| shown.iter().position(|&index| index == to));
        if let Some(at) = at {
            self.scroll.scroll_to_item(at);
        }
        cx.notify();
    }
}

/// The options in view for a field that holds `text`, and which of them is highlighted.
/// `typed` says that typing brought the list up, not its button or an arrow key.
fn view(
    options: &[SharedString],
    text: &str,
    matching: ComboboxMatching,
    typed: bool,
) -> (Vec<usize>, Option<usize>) {
    let all = || (0..options.len()).collect::<Vec<_>>();
    match (typed, matching) {
        (true, ComboboxMatching::Filter) => {
            let shown = containing(options, text);
            let first = shown.first().copied().filter(|_| !text.is_empty());
            (shown, first)
        }
        (true, ComboboxMatching::Highlight) => (all(), starting(options, text)),
        (false, _) => (
            all(),
            exact(options, text).or_else(|| starting(options, text)),
        ),
    }
}

/// Puts the option at `index` in the field and closes the list.
fn choose(
    state: &Entity<State>,
    input: &Entity<InputState>,
    index: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let label = state.update(cx, |state, cx| {
        let label = state.options.get(index).cloned();
        state.chosen.clone_from(&label);
        state.close(cx);
        label
    });
    input.update(cx, |input, cx| {
        input.focus(window, cx);
        if let Some(label) = label {
            // As typing would: the application hears of it, and can undo it.
            input.replace_all(label, window, cx);
        }
    });
}

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let id = ElementId::from(("native-skin-combobox", self.state.entity_id()));
        let state = window.use_keyed_state(id.clone(), cx, {
            let input = self.state.clone();
            move |window, cx| State::new(&input, window, cx)
        });
        let options: Rc<[SharedString]> = self.options.into();
        let disabled = self.disabled;
        state.update(cx, |state, cx| {
            state.options = options.clone();
            state.matching = self.matching;
            if disabled {
                state.close(cx);
            }
        });

        let look = combobox_look(skin, palette(cx));
        let mut field = input_look(skin, palette(cx));
        field.text_size = text_size(skin, field.text_size, cx);
        // The button reaches the field's end.
        field.padding_right = 0.;
        let button = button(&state, &self.state, &look, &field, disabled, cx);
        let text = self.state.read(cx).value();
        let input_focus = self.state.focus_handle(cx);
        let field = Field {
            state: self.state.clone(),
            shape: Shape::Line,
            disabled,
            skin,
            look: field,
            tooltip: self.tooltip,
            aria_label: self.accessibility_label,
            style: StyleRefinement::default(),
            trailing: vec![button],
        }
        .render(window, cx);
        let anchor = div().w_full().child(field).on_prepaint({
            let state = state.clone();
            move |bounds, _, cx| {
                state.update(cx, |state, _| state.bounds = bounds);
            }
        });

        let list = list(&state, &self.state, skin, &look, &options, &text, cx);
        let is_open = list.is_some();
        let popup = Popup::new("popup", anchor)
            .anchor(Anchor::TopLeft)
            .offset(px(look.list_gap))
            .w_full()
            .when_some(list, Popup::content);

        let keys = keys(&state, &self.state, is_open).child(popup);
        let mut combobox = BaseCombobox::new(id)
            .open(is_open)
            .disabled(disabled)
            .content_focus_handle(&input_focus)
            .on_open_change({
                let state = state.clone();
                let input = self.state.clone();
                move |opening, _, cx| {
                    let text = input.read(cx).value();
                    state.update(cx, |state, cx| {
                        if !opening {
                            state.close(cx);
                        } else if std::mem::take(&mut state.passing) {
                            cx.propagate();
                        } else {
                            state.open(&text, false, cx);
                        }
                    });
                }
            })
            // An Enter that the list did not take goes on, to a dialog around, say.
            .on_confirm(|_, cx| cx.propagate())
            .w_full()
            .min_w_0()
            .child(keys);
        combobox.style().refine(&self.style);
        combobox
    }
}

/// What holds the field and takes its keys for the list, before base's root does.
fn keys(state: &Entity<State>, input: &Entity<InputState>, is_open: bool) -> Div {
    let walk = |down: bool| {
        let state = state.clone();
        let input = input.clone();
        move |cx: &mut App| {
            if state.read(cx).list.is_none() {
                // Base's root opens the list.
                cx.propagate();
                return;
            }
            let text = input.read(cx).value();
            state.update(cx, |state, cx| state.walk(&text, down, cx));
        }
    };
    let (up, down) = (walk(false), walk(true));
    let enter = {
        let state = state.clone();
        let input = input.clone();
        move |_: &Enter, window: &mut Window, cx: &mut App| {
            let Some(list) = &state.read(cx).list else {
                return;
            };
            if let Some(index) = list.highlighted {
                // Before the field, so that it reports no Enter of its own.
                cx.stop_propagation();
                choose(&state, &input, index, window, cx);
            } else {
                state.update(cx, State::close);
            }
        }
    };
    let escape = {
        let state = state.clone();
        move |_: &Escape, _: &mut Window, cx: &mut App| {
            if state.read(cx).list.is_some() {
                cx.stop_propagation();
                state.update(cx, State::close);
            }
        }
    };
    let confirm = {
        let state = state.clone();
        move |_: &Confirm, _: &mut Window, cx: &mut App| {
            // Base's root, drawn closed, would open the list for it.
            if !is_open {
                state.update(cx, |state, _| state.passing = true);
            }
            cx.propagate();
        }
    };
    let right_press = {
        let state = state.clone();
        move |event: &MouseDownEvent, _: &mut Window, cx: &mut App| {
            // Base gives a field no menu while a popup is up, so the list goes first.
            if event.button == MouseButton::Right && state.read(cx).bounds.contains(&event.position)
            {
                state.update(cx, State::close);
            }
        }
    };
    div()
        .w_full()
        .capture_any_mouse_down(right_press)
        .capture_action(enter)
        .capture_action(escape)
        .on_action(move |_: &SelectUp, _, cx| up(cx))
        .on_action(move |_: &SelectDown, _, cx| down(cx))
        .on_action(confirm)
}

/// The button in the field's end.
fn button(
    state: &Entity<State>,
    input: &Entity<InputState>,
    look: &ComboboxLook,
    field: &InputLook,
    disabled: bool,
    cx: &App,
) -> AnyElement {
    let rest = if disabled { look.disabled } else { look.rest };
    let (hover, pressed) = (look.hover, look.pressed);
    let state = state.clone();
    let input = input.clone();
    let button = BaseButton::new(BUTTON_SELECTOR)
        .accessibility_label(labels(cx).show_options)
        // The field keeps the focus, and the keyboard has Down.
        .focusable(false)
        .disabled(disabled)
        .debug_selector(|| BUTTON_SELECTOR.to_owned())
        .group(GROUP)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .ml(px(look.gap))
        .mr(px(look.end))
        .w(px(look.width))
        .h(px(look.height))
        .pr(px(look.glyph_nudge))
        .bg(rest.fill)
        .cursor_default()
        .map(|this| match look.line {
            Some(line) => {
                let line = if disabled { line.opacity(0.5) } else { line };
                // At the field's corners.
                this.border_l_1()
                    .border_color(line)
                    .rounded_tr(px(field.radius))
                    .rounded_br(px(field.radius))
            }
            None => this.rounded(px(look.radius)),
        })
        .when(!disabled, |this| {
            this.hover(move |style| style.bg(hover.fill))
                .active(move |style| style.bg(pressed.fill))
        })
        .on_click(move |_, window, cx| {
            input.update(cx, |input, cx| input.focus(window, cx));
            let text = input.read(cx).value();
            state.update(cx, |state, cx| {
                if state.list.is_some() {
                    state.close(cx);
                } else {
                    state.open(&text, false, cx);
                }
            });
        })
        .child(
            svg()
                // The skin's own shape, which needs nothing from the application's assets.
                .data(look.glyph)
                // Only an element with an id can follow a group's pressed state.
                .id("glyph")
                .flex_shrink_0()
                .size(px(look.glyph_size))
                .text_color(rest.glyph)
                .when(!disabled, |this| {
                    this.group_hover(GROUP, move |style| style.text_color(hover.glyph))
                        .group_active(GROUP, move |style| style.text_color(pressed.glyph))
                }),
        );
    button.into_any_element()
}

/// The open list of a field that holds `text`, if it is open.
fn list(
    state: &Entity<State>,
    input: &Entity<InputState>,
    skin: Skin,
    look: &ComboboxLook,
    options: &[SharedString],
    text: &str,
    cx: &App,
) -> Option<Stateful<Div>> {
    let current = state.read(cx);
    let open = current.list.as_ref()?;
    let (shown, _) = view(options, text, current.matching, open.typed);
    if shown.is_empty() {
        return None;
    }
    let mut menu = list_look(skin, palette(cx));
    menu.text_size = text_size(skin, menu.text_size, cx);
    let hover: OnOption = {
        let state = state.clone();
        Rc::new(move |index, _, cx| state.update(cx, |state, cx| state.highlight(index, cx)))
    };
    let pick: OnOption = {
        let state = state.clone();
        let input = input.clone();
        Rc::new(move |index, window, cx| choose(&state, &input, index, window, cx))
    };
    let panel = panel("list", &menu, current.bounds.size.width)
        .role(Role::ListBox)
        .on_mouse_down(MouseButton::Left, |_, window, cx| {
            // The field keeps the focus, and what is under the list gets nothing.
            window.prevent_default();
            cx.stop_propagation();
        })
        .on_mouse_down_out({
            let state = state.clone();
            move |event: &MouseDownEvent, _, cx| {
                // A press in the field is the field's, and its button closes the list.
                if !state.read(cx).bounds.contains(&event.position) {
                    state.update(cx, State::close);
                }
            }
        });
    let options = OptionList {
        menu: &menu,
        labels: options,
        shown: &shown,
        chosen: exact(options, text),
        highlighted: open.highlighted,
        on_hover: hover,
        on_choose: pick,
    };
    Some(options.fill(
        panel,
        Some(Scrolling {
            handle: current.scroll.clone(),
            height: look.list_height,
            bar: scrollbar_look(skin, palette(cx)),
        }),
    ))
}
