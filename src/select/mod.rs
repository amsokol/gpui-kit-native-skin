//! A choice of one option from a short list: [`gpui::base::Select`] and
//! [`gpui::base::Popup`] behave, this module draws.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::actions::{Confirm, SelectDown, SelectUp};
use gpui::base::{DeferredPopover, ElementExt as _, GlobalState, Popup, Select as BaseSelect};
use gpui::component::{Icon, IconName, Sizable as _};
use gpui::prelude::*;
use gpui::{
    Anchor, App, Bounds, Div, ElementId, Entity, FocusHandle, MouseButton, MouseDownEvent, Pixels,
    Role, SharedString, Stateful, StyleRefinement, Subscription, Window, div, px,
};

use self::look::{Mark, MenuLook, RowPaint, TriggerLook, menu_look, menu_offset, trigger_look};
use crate::Skin;
use crate::draw::{GROUP, edge_line, focus_rings, palette, surface};
use crate::skin::text_size;

type ChangeHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
/// Closes the list with the option at this position chosen.
type Choose = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A select that looks like the system's: macOS's pop-up button, Windows' combo box,
/// GNOME's drop-down.
///
/// The application owns the chosen value: it gives it with [`Select::selected`] and
/// takes the new one in [`Select::on_change`]. The list does not scroll, so keep it
/// short.
///
/// [`Styled`] methods apply on top of the skin's look of the closed select.
#[derive(IntoElement)]
pub struct Select<T: Clone + PartialEq + 'static> {
    id: ElementId,
    options: Vec<(T, SharedString)>,
    selected: Option<T>,
    disabled: bool,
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

    fn choose(&self, state: &Entity<State>) -> Choose {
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
    highlighted: usize,
    trigger_focus: FocusHandle,
    list_focus: FocusHandle,
    trigger_bounds: Bounds<Pixels>,
    _list_blur: Subscription,
    _list_tab: Subscription,
}

impl State {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let list_focus = cx.focus_handle();
        // The focus moving elsewhere, with Tab for one, closes the list.
        let list_blur = cx.on_blur(&list_focus, window, |state, _, cx| {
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
                && state.read(cx).list_focus.is_focused(window)
            {
                close(&state, window, cx);
            }
        });
        Self {
            open: None,
            highlighted: 0,
            trigger_focus: cx.focus_handle(),
            list_focus,
            trigger_bounds: Bounds::default(),
            _list_blur: list_blur,
            _list_tab: list_tab,
        }
    }
}

/// Opens the list with the option at `highlighted` under the keyboard.
fn open(state: &Entity<State>, highlighted: usize, window: &mut Window, cx: &mut App) {
    let token = GlobalState::register_deferred_popover(cx);
    let list_focus = state.update(cx, |state, cx| {
        state.open = Some(token);
        state.highlighted = highlighted;
        cx.notify();
        state.list_focus.clone()
    });
    list_focus.focus(window, cx);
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
        let (is_open, highlighted, trigger_focus, list_focus, trigger_bounds) = {
            let state = state.read(cx);
            (
                state.open.is_some(),
                state.highlighted,
                state.trigger_focus.clone(),
                state.list_focus.clone(),
                state.trigger_bounds,
            )
        };
        let disabled = self.disabled;
        let is_open = is_open && !disabled;
        let chosen = self.selected_index();
        let label = chosen
            .and_then(|index| self.options.get(index))
            .map_or_default(|(_, label)| label.clone());
        let choose = self.choose(&state);

        let ring = !disabled
            && !is_open
            && trigger_focus.is_focused(window)
            && window.last_input_was_keyboard();

        let offset = menu_offset(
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

        let popup = Popup::new("popup", face)
            .anchor(Anchor::TopLeft)
            .offset(px(offset))
            .when(is_open, |popup| {
                let labels = self.options.iter().map(|(_, label)| label.clone());
                let list = List {
                    menu,
                    state: state.clone(),
                    focus: list_focus.clone(),
                    count: self.options.len(),
                    chosen,
                    highlighted,
                    min_width: trigger_bounds.size.width,
                    choose,
                };
                popup.content(list.render(labels.collect()))
            });

        BaseSelect::new(self.id)
            .open(is_open)
            .disabled(disabled)
            .focus_handle(&trigger_focus)
            .content_focus_handle(&list_focus)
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
    count: usize,
    chosen: Option<usize>,
    highlighted: usize,
    min_width: Pixels,
    choose: Choose,
}

impl List {
    fn render(self, labels: Vec<SharedString>) -> Stateful<Div> {
        let rows = labels
            .into_iter()
            .enumerate()
            .map(|(index, label)| self.row(index, label))
            .collect::<Vec<_>>();
        let Self {
            menu,
            state,
            focus,
            count,
            highlighted,
            min_width,
            choose,
            ..
        } = self;
        let highlight = |state: &Entity<State>, index: usize, cx: &mut App| {
            state.update(cx, |state, cx| {
                state.highlighted = index;
                cx.notify();
            });
        };
        let up = {
            let state = state.clone();
            move |_: &SelectUp, _: &mut Window, cx: &mut App| {
                highlight(&state, highlighted.saturating_sub(1), cx);
            }
        };
        let down = {
            let state = state.clone();
            move |_: &SelectDown, _: &mut Window, cx: &mut App| {
                let last = count.saturating_sub(1);
                highlight(&state, highlighted.saturating_add(1).min(last), cx);
            }
        };

        div()
            .id("list")
            .role(Role::ListBox)
            .track_focus(&focus)
            .flex()
            .flex_col()
            .gap(px(menu.row_spacing))
            .px(px(menu.padding_x))
            .py(px(menu.padding_y))
            .min_w(min_width.max(px(menu.min_width)))
            .rounded(px(menu.radius))
            .bg(menu.background)
            .when_some(menu.border, |this, color| {
                this.border_1().border_color(color)
            })
            .shadow(menu.shadows)
            .text_size(px(menu.text_size))
            .font_weight(menu.text_weight)
            .line_height(gpui::relative(1.25))
            .whitespace_nowrap()
            .cursor_default()
            .on_action(up)
            .on_action(down)
            .on_action(move |_: &Confirm, window, cx| choose(highlighted, window, cx))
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
            })
            .children(rows)
    }

    fn row(&self, index: usize, label: SharedString) -> Stateful<Div> {
        let menu = &self.menu;
        let chosen = self.chosen == Some(index);
        let highlighted = self.highlighted == index;
        let RowPaint {
            background,
            foreground,
        } = match (chosen, highlighted) {
            (false, false) => menu.row,
            (true, false) => menu.chosen,
            (false, true) => menu.highlighted,
            (true, true) => menu.chosen_highlighted,
        };
        let check = || {
            // A slot of a fixed width, so that the labels line up.
            div().flex_none().w(px(14.)).when(chosen, |this| {
                this.child(Icon::new(IconName::Check).with_size(px(14.)))
            })
        };
        let state = self.state.clone();
        let choose = self.choose.clone();

        div()
            .id(("option", index))
            .debug_selector(|| format!("{OPTION_SELECTOR}-{index}"))
            .role(Role::ListBoxOption)
            .aria_label(label.clone())
            .aria_selected(chosen)
            .when(
                highlighted,
                StatefulInteractiveElement::aria_active_descendant,
            )
            .relative()
            .flex()
            .items_center()
            .gap(px(menu.mark_gap))
            .h(px(menu.row_height))
            .pl(px(menu.row_padding))
            .pr(px(menu.row_padding_end))
            .rounded(px(menu.row_radius))
            .bg(background)
            .text_color(foreground)
            .on_hover(move |hovered, _, cx| {
                if *hovered {
                    state.update(cx, |state, cx| {
                        state.highlighted = index;
                        cx.notify();
                    });
                }
            })
            .on_click(move |_, window, cx| choose(index, window, cx))
            .when(menu.mark == Mark::CheckBefore, |this| this.child(check()))
            .child(div().flex_1().child(label))
            .when(menu.mark == Mark::CheckAfter, |this| this.child(check()))
            .when_some(
                match menu.mark {
                    Mark::Pill(color) if chosen => Some(color),
                    _ => None,
                },
                |this, color| {
                    this.child(
                        div()
                            .absolute()
                            .left(px(1.))
                            .top(px((menu.row_height - 16.) / 2.))
                            .w(px(3.))
                            .h(px(16.))
                            .rounded(px(1.5))
                            .bg(color),
                    )
                },
            )
    }
}

/// How tests find the closed select and its options.
const TRIGGER_SELECTOR: &str = "native-skin-select";
const OPTION_SELECTOR: &str = "native-skin-option";
