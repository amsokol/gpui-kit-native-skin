//! The combo box in a window: opening, typing, choosing and leaving it.

use std::{cell::RefCell, rc::Rc};

use gpui::base::Root;
use gpui::base::actions::{Cancel, Confirm};
use gpui::base::input::{InputEvent, InputState};
use gpui::{
    AppContext as _, Context, Entity, Focusable as _, InteractiveElement as _, IntoElement,
    Modifiers, MouseButton, ParentElement as _, Render, SharedString, Styled as _, Subscription,
    TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::{BUTTON_SELECTOR, Combobox, ComboboxMatching, view};
use crate::input::FIELD_SELECTOR;
use crate::menu::commands::MENU_SELECTOR;
use crate::menu::list::OPTION_SELECTOR;
use crate::{Button, Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];
const FONTS: [&str; 4] = ["Arial", "Courier", "Garamond", "Courier New"];

/// What a closed list shows.
const CLOSED: [usize; 0] = [];

/// What the window around the combo box heard.
type Heard = Rc<RefCell<Vec<&'static str>>>;

struct Harness {
    state: Entity<InputState>,
    options: Vec<SharedString>,
    matching: ComboboxMatching,
    disabled: bool,
    heard: Heard,
    _events: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let confirms = self.heard.clone();
        let cancels = self.heard.clone();
        div()
            .size(px(600.))
            .pt(px(20.))
            .pl(px(50.))
            // As a dialog around the field would.
            .on_action(move |_: &Confirm, _, _| confirms.borrow_mut().push("confirm"))
            .on_action(move |_: &Cancel, _, _| cancels.borrow_mut().push("cancel"))
            .child(
                Combobox::new(&self.state)
                    .options(self.options.clone())
                    .matching(self.matching)
                    .disabled(self.disabled)
                    .w(px(200.)),
            )
    }
}

#[derive(Clone)]
struct Setup {
    skin: Skin,
    matching: ComboboxMatching,
    value: &'static str,
    disabled: bool,
    options: Vec<SharedString>,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            skin: Skin::Adwaita,
            matching: ComboboxMatching::Filter,
            value: "",
            disabled: false,
            options: FONTS.into_iter().map(SharedString::from).collect(),
        }
    }
}

/// A window with a combo box whose field has the focus.
fn open(
    cx: &mut TestAppContext,
    setup: Setup,
) -> (&mut VisualTestContext, Entity<InputState>, Heard) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, setup.skin);
    });
    let heard = Heard::default();
    let harness_heard = heard.clone();
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let state = cx.new(|cx| InputState::new(window, cx).default_value(setup.value));
        let events = cx.subscribe(&state, |harness: &mut Harness, _, event, _| {
            let name = match event {
                InputEvent::Change => "change",
                InputEvent::PressEnter { .. } => "enter",
                _ => return,
            };
            harness.heard.borrow_mut().push(name);
        });
        Harness {
            state,
            options: setup.options,
            matching: setup.matching,
            disabled: setup.disabled,
            heard: harness_heard,
            _events: events,
        }
    });
    cx.update(|window, _| window.activate_window());
    draw(cx);
    let state = view.read_with(cx, |harness, _| harness.state.clone());
    cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
    draw(cx);
    (cx, state, heard)
}

/// Draws twice: a popup places itself with the bounds of the frame before.
fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn option(index: usize) -> &'static str {
    Box::leak(format!("{OPTION_SELECTOR}-{index}").into_boxed_str())
}

/// The options in the list, by their place among all.
fn listed(cx: &mut VisualTestContext) -> Vec<usize> {
    (0..FONTS.len())
        .filter(|&index| cx.debug_bounds(option(index)).is_some())
        .collect()
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    draw(cx);
}

fn type_text(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    draw(cx);
}

/// What was heard, in no order: the field's events arrive after the actions.
fn sorted(heard: &Heard) -> Vec<&'static str> {
    let mut heard = heard.borrow().clone();
    heard.sort_unstable();
    heard
}

fn value(cx: &mut VisualTestContext, state: &Entity<InputState>) -> String {
    state.read_with(cx, |state, _| state.value().to_string())
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<InputState>) -> bool {
    cx.update(|window, cx| state.focus_handle(cx).is_focused(window))
}

#[gpui::test]
fn the_button_opens_and_closes_the_list(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, state, _) = open(
            cx,
            Setup {
                skin,
                // A value does not narrow the list that the button opens.
                value: "Courier",
                ..Setup::default()
            },
        );
        assert_eq!(listed(cx), CLOSED, "{skin:?}");
        click(cx, BUTTON_SELECTOR);
        assert_eq!(listed(cx), [0, 1, 2, 3], "{skin:?}");
        assert!(is_focused(cx, &state), "{skin:?}");
        click(cx, BUTTON_SELECTOR);
        assert_eq!(listed(cx), CLOSED, "{skin:?}");
    }
}

#[gpui::test]
fn the_keys_open_walk_and_choose(cx: &mut TestAppContext) {
    let (cx, state, heard) = open(cx, Setup::default());
    press(cx, "down");
    assert_eq!(listed(cx), [0, 1, 2, 3]);
    press(cx, "down down down up enter");
    assert_eq!(listed(cx), CLOSED);
    assert_eq!(value(cx, &state), "Courier");
    assert!(is_focused(cx, &state));
    // The application hears of the new text, not of an Enter.
    assert_eq!(*heard.borrow(), ["change"]);
}

#[gpui::test]
fn a_click_on_an_option_chooses_it(cx: &mut TestAppContext) {
    let (cx, state, _) = open(cx, Setup::default());
    click(cx, BUTTON_SELECTOR);
    click(cx, option(2));
    assert_eq!(listed(cx), CLOSED);
    assert_eq!(value(cx, &state), "Garamond");
    assert!(is_focused(cx, &state));
}

#[gpui::test]
fn enter_goes_on_past_a_closed_list(cx: &mut TestAppContext) {
    let (cx, state, heard) = open(
        cx,
        Setup {
            value: "Mine",
            ..Setup::default()
        },
    );
    press(cx, "enter");
    assert_eq!(listed(cx), CLOSED);
    assert_eq!(value(cx, &state), "Mine");
    assert_eq!(sorted(&heard), ["confirm", "enter"]);
}

#[gpui::test]
fn typing_narrows_the_list_and_enter_takes_the_first(cx: &mut TestAppContext) {
    let (cx, state, _) = open(cx, Setup::default());
    type_text(cx, "OU");
    assert_eq!(listed(cx), [1, 3]);
    press(cx, "enter");
    assert_eq!(listed(cx), CLOSED);
    assert_eq!(value(cx, &state), "Courier");
}

#[gpui::test]
fn text_that_no_option_has_closes_a_narrowed_list(cx: &mut TestAppContext) {
    let (cx, state, heard) = open(cx, Setup::default());
    type_text(cx, "ariz");
    assert_eq!(listed(cx), CLOSED);
    press(cx, "enter");
    assert_eq!(value(cx, &state), "ariz");
    assert!(heard.borrow().contains(&"confirm"));
    press(cx, "backspace");
    assert_eq!(listed(cx), [0]);
}

#[gpui::test]
fn a_highlighting_list_keeps_every_option(cx: &mut TestAppContext) {
    let setup = Setup {
        matching: ComboboxMatching::Highlight,
        ..Setup::default()
    };
    let (cx, state, heard) = open(cx, setup);
    type_text(cx, "gar");
    assert_eq!(listed(cx), [0, 1, 2, 3]);
    press(cx, "enter");
    assert_eq!(value(cx, &state), "Garamond");
    // Text that begins no option stays, and Enter goes on.
    heard.borrow_mut().clear();
    type_text(cx, "x");
    assert_eq!(listed(cx), [0, 1, 2, 3]);
    press(cx, "enter");
    assert_eq!(listed(cx), CLOSED);
    assert_eq!(value(cx, &state), "Garamondx");
    assert_eq!(sorted(&heard), ["change", "confirm", "enter"]);
}

#[gpui::test]
fn escape_closes_the_list_and_then_goes_on(cx: &mut TestAppContext) {
    let (cx, state, heard) = open(cx, Setup::default());
    type_text(cx, "ar");
    press(cx, "escape");
    assert_eq!(listed(cx), CLOSED);
    assert_eq!(value(cx, &state), "ar");
    assert!(is_focused(cx, &state));
    assert!(!heard.borrow().contains(&"cancel"));
    press(cx, "escape");
    assert!(heard.borrow().contains(&"cancel"));
}

#[gpui::test]
fn a_press_outside_closes_the_list(cx: &mut TestAppContext) {
    let (cx, _, _) = open(cx, Setup::default());
    press(cx, "down");
    cx.simulate_click(point(px(590.), px(590.)), Modifiers::default());
    draw(cx);
    assert_eq!(listed(cx), CLOSED);
}

#[gpui::test]
fn a_right_press_in_the_field_trades_the_list_for_the_menu(cx: &mut TestAppContext) {
    let (cx, _, _) = open(cx, Setup::default());
    press(cx, "down");
    let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
    let place = point(field.left() + px(14.), field.center().y);
    cx.simulate_mouse_down(place, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(place, MouseButton::Right, Modifiers::default());
    draw(cx);
    assert_eq!(listed(cx), CLOSED);
    assert!(cx.debug_bounds(MENU_SELECTOR).is_some());
}

#[gpui::test]
fn a_disabled_combo_box_does_not_open(cx: &mut TestAppContext) {
    for skin in SKINS {
        let setup = Setup {
            skin,
            disabled: true,
            ..Setup::default()
        };
        let (cx, state, _) = open(cx, setup);
        click(cx, BUTTON_SELECTOR);
        press(cx, "down");
        type_text(cx, "a");
        assert_eq!(listed(cx), CLOSED, "{skin:?}");
        assert_eq!(value(cx, &state), "", "{skin:?}");
    }
}

#[gpui::test]
fn a_long_list_scrolls_to_the_highlighted_option(cx: &mut TestAppContext) {
    let setup = Setup {
        skin: Skin::Mac,
        value: "Item 30",
        options: (0..40)
            .map(|index| format!("Item {index}").into())
            .collect(),
        ..Setup::default()
    };
    let (cx, _, _) = open(cx, setup);
    click(cx, BUTTON_SELECTOR);
    let button = cx.debug_bounds(BUTTON_SELECTOR).unwrap();
    let row = cx.debug_bounds(option(30)).unwrap();
    // Five rows of 24 px, and the margins around them.
    assert!(row.top() > button.bottom(), "{row:?}");
    assert!(row.bottom() < button.bottom() + px(140.), "{row:?}");
    // The keys keep the highlight in view.
    press(cx, "down down down down down down down down");
    let row = cx.debug_bounds(option(38)).unwrap();
    assert!(row.bottom() < button.bottom() + px(140.), "{row:?}");
}

/// A combo box between two buttons, in a window whose root moves the focus on Tab.
struct Neighbors {
    state: Entity<InputState>,
}

impl Render for Neighbors {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size(px(400.))
            .child(Combobox::new(&self.state).options(FONTS))
            .child(Button::new("after").label("After"))
    }
}

#[gpui::test]
fn tab_leaves_the_field_and_closes_the_list(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| Neighbors {
            state: cx.new(|cx| InputState::new(window, cx)),
        });
        Root::new(view, window, cx)
    });
    cx.update(|window, _| window.activate_window());
    draw(cx);
    click(cx, FIELD_SELECTOR);
    press(cx, "down");
    assert_eq!(listed(cx), [0, 1, 2, 3]);
    press(cx, "tab");
    assert_eq!(listed(cx), CLOSED);
}

#[test]
fn what_is_in_view_depends_on_how_the_list_was_brought_up() {
    let options: Vec<SharedString> = FONTS.into_iter().map(SharedString::from).collect();
    let filter = ComboboxMatching::Filter;
    let highlight = ComboboxMatching::Highlight;
    // Not by typing: every option, and the one in the field highlighted.
    for matching in [filter, highlight] {
        assert_eq!(
            view(&options, "courier", matching, false),
            (vec![0, 1, 2, 3], Some(1))
        );
    }
    assert_eq!(view(&options, "cour", filter, true), (vec![1, 3], Some(1)));
    assert_eq!(view(&options, "", filter, true), (vec![0, 1, 2, 3], None));
    assert_eq!(view(&options, "mono", filter, true), (vec![], None));
    assert_eq!(
        view(&options, "gar", highlight, true),
        (vec![0, 1, 2, 3], Some(2))
    );
    assert_eq!(
        view(&options, "mono", highlight, true),
        (vec![0, 1, 2, 3], None)
    );
}
