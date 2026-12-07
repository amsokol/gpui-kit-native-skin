//! The menu of a field in a window: what its commands do, and how it opens and closes.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::base::input::{InputEvent, InputState};
use gpui::{
    AppContext as _, ClipboardItem, Context, Entity, Focusable as _, IntoElement, Modifiers,
    MouseButton, ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext,
    Window, div, point, px,
};

use super::{FIELD_SELECTOR, Input};
use crate::draw::FOCUS_RING_SELECTOR;
use crate::menu::rows::{COMMAND_SELECTOR, MENU_SELECTOR};
use crate::{Skin, set_skin};

struct Harness {
    state: Entity<InputState>,
    disabled: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size(px(600.))
            .child(Input::new(&self.state).disabled(self.disabled).w(px(200.)))
    }
}

fn open(
    cx: &mut TestAppContext,
    skin: Skin,
    build: fn(InputState) -> InputState,
    disabled: bool,
) -> (&mut VisualTestContext, Entity<InputState>) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let (view, cx) = cx.add_window_view(move |window, cx| Harness {
        state: cx.new(|cx| build(InputState::new(window, cx))),
        disabled,
    });
    cx.update(|window, _| window.activate_window());
    draw(cx);
    let state = view.read_with(cx, |harness, _| harness.state.clone());
    (cx, state)
}

fn ada(state: InputState) -> InputState {
    state.default_value("Ada")
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

/// Presses the right button on the first letters of the field.
fn right_press(cx: &mut VisualTestContext) {
    let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
    let place = point(field.left() + px(14.), field.center().y);
    cx.simulate_mouse_down(place, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(place, MouseButton::Right, Modifiers::default());
    draw(cx);
}

fn select_all(cx: &mut VisualTestContext, state: &Entity<InputState>) {
    cx.update(|window, cx| {
        state.update(cx, |state, cx| {
            state.focus(window, cx);
            state.select_all(window, cx);
        });
    });
    draw(cx);
}

/// Clicks the line of the menu at `index`, separators counted.
fn command(cx: &mut VisualTestContext, index: usize) {
    let selector: &'static str = Box::leak(format!("{COMMAND_SELECTOR}-{index}").into_boxed_str());
    let row = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(row.center(), Modifiers::default());
    draw(cx);
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    draw(cx);
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(MENU_SELECTOR).is_some()
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<InputState>) -> bool {
    cx.update(|window, cx| state.focus_handle(cx).is_focused(window))
}

fn value(cx: &mut VisualTestContext, state: &Entity<InputState>) -> String {
    state.read_with(cx, |state, _| state.value().to_string())
}

fn clipboard(cx: &mut VisualTestContext) -> Option<String> {
    cx.read_from_clipboard().and_then(|item| item.text())
}

fn copy_to_clipboard(cx: &mut VisualTestContext, text: &str) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.to_owned()));
}

#[gpui::test]
fn each_system_has_its_commands(cx: &mut TestAppContext) {
    for (skin, lines) in [(Skin::Mac, 5), (Skin::Windows, 5), (Skin::Adwaita, 6)] {
        let (cx, _) = open(cx, skin, ada, false);
        right_press(cx);
        assert!(is_open(cx), "{skin:?}");
        let found = (0..8)
            .filter(|index| {
                let selector = format!("{COMMAND_SELECTOR}-{index}");
                cx.debug_bounds(Box::leak(selector.into_boxed_str()))
                    .is_some()
            })
            .count();
        // A separator is no command.
        let separators = usize::from(skin != Skin::Windows);
        assert_eq!(found, lines - separators, "{skin:?}");
    }
}

#[gpui::test]
fn copy_takes_the_selection_and_the_focus_returns(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Windows, ada, false);
    select_all(cx, &state);
    right_press(cx);
    assert!(!is_focused(cx, &state), "the menu has it");
    command(cx, 1);
    assert_eq!(clipboard(cx).as_deref(), Some("Ada"));
    assert_eq!(value(cx, &state), "Ada");
    assert!(!is_open(cx));
    assert!(is_focused(cx, &state));
}

#[gpui::test]
fn cut_and_paste_change_the_text(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Adwaita, ada, false);
    select_all(cx, &state);
    right_press(cx);
    command(cx, 0);
    assert_eq!(value(cx, &state), "");
    assert_eq!(clipboard(cx).as_deref(), Some("Ada"));

    copy_to_clipboard(cx, "Grace");
    right_press(cx);
    command(cx, 2);
    assert_eq!(value(cx, &state), "Grace");
}

#[gpui::test]
fn without_a_selection_there_is_nothing_to_cut(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Mac, ada, false);
    copy_to_clipboard(cx, "old");
    right_press(cx);
    for index in [0, 1] {
        command(cx, index);
        assert!(is_open(cx), "{index}");
    }
    assert_eq!(value(cx, &state), "Ada");
    assert_eq!(clipboard(cx).as_deref(), Some("old"));
}

#[gpui::test]
fn without_text_on_the_clipboard_there_is_nothing_to_paste(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Mac, ada, false);
    // Nothing at all, and then a text with nothing in it.
    for empty in [false, true] {
        if empty {
            copy_to_clipboard(cx, "");
        }
        right_press(cx);
        command(cx, 2);
        assert!(is_open(cx), "{empty}");
        keys(cx, "escape");
    }
    copy_to_clipboard(cx, "x");
    right_press(cx);
    command(cx, 2);
    assert!(!is_open(cx));
    assert!(value(cx, &state).contains('x'));
}

#[gpui::test]
fn an_empty_field_has_nothing_to_select(cx: &mut TestAppContext) {
    // A placeholder is no text of the field's.
    let (cx, state) = open(cx, Skin::Windows, |state| state.placeholder("Name"), false);
    right_press(cx);
    command(cx, 4);
    assert!(is_open(cx));
    keys(cx, "escape");

    copy_to_clipboard(cx, "x");
    right_press(cx);
    command(cx, 2);
    assert_eq!(value(cx, &state), "x");
    right_press(cx);
    command(cx, 4);
    assert!(!is_open(cx));
}

#[gpui::test]
fn a_password_is_not_copied(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Windows, |state| ada(state).masked(true), false);
    copy_to_clipboard(cx, "old");
    select_all(cx, &state);
    right_press(cx);
    command(cx, 0);
    command(cx, 1);
    assert!(is_open(cx));
    assert_eq!(value(cx, &state), "Ada");
    assert_eq!(clipboard(cx).as_deref(), Some("old"));
}

#[gpui::test]
fn the_keyboard_passes_what_cant_be_chosen(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Mac, ada, false);
    copy_to_clipboard(cx, "x");
    right_press(cx);
    // Cut and Copy have nothing to take, so the first is Paste.
    keys(cx, "down enter");
    assert!(!is_open(cx));
    assert!(value(cx, &state).contains('x'));
    assert!(is_focused(cx, &state));
}

#[gpui::test]
fn escape_tab_and_a_press_elsewhere_close_the_menu(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Adwaita, ada, false);
    for key in ["escape", "tab"] {
        right_press(cx);
        keys(cx, key);
        assert!(!is_open(cx), "{key}");
        assert!(is_focused(cx, &state), "{key}");
    }
    right_press(cx);
    cx.simulate_click(point(px(500.), px(500.)), Modifiers::default());
    draw(cx);
    assert!(!is_open(cx));
    // A right press on the field again opens it anew.
    right_press(cx);
    right_press(cx);
    assert!(is_open(cx));
}

#[gpui::test]
fn the_field_keeps_its_ring_while_the_menu_is_open(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Mac, ada, false);
    right_press(cx);
    assert!(is_open(cx));
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some());
}

/// `reference/input.md` tells the application what it hears while the menu is open.
#[gpui::test]
fn the_state_reports_a_blur_while_the_menu_is_open(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Adwaita, ada, false);
    select_all(cx, &state);
    let heard = Rc::new(RefCell::new(Vec::new()));
    let events = heard.clone();
    cx.update(|_, cx| {
        cx.subscribe(&state, move |_, event: &InputEvent, _| match event {
            InputEvent::Focus => events.borrow_mut().push("focus"),
            InputEvent::Blur => events.borrow_mut().push("blur"),
            _ => {}
        })
        .detach();
    });
    right_press(cx);
    assert_eq!(*heard.borrow(), ["blur"]);
    keys(cx, "escape");
    assert_eq!(*heard.borrow(), ["blur", "focus"]);
}

#[gpui::test]
fn the_application_can_turn_the_menu_off(cx: &mut TestAppContext) {
    let (cx, _) = open(
        cx,
        Skin::Windows,
        |state| ada(state).context_menu(false),
        false,
    );
    right_press(cx);
    assert!(!is_open(cx));
}

#[gpui::test]
fn a_disabled_field_has_no_menu(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Windows, ada, true);
    right_press(cx);
    assert!(!is_open(cx));
}

#[gpui::test]
fn the_menu_of_gnome_is_centered_under_the_pointer(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Adwaita, ada, false);
    let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
    let at = point(field.center().x, field.center().y);
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    draw(cx);
    let menu = cx.debug_bounds(MENU_SELECTOR).unwrap();
    // Past the arrow.
    assert!((menu.top() - at.y - px(12.)).abs() <= px(1.));
    assert!((menu.center().x - at.x).abs() <= px(1.));
}
