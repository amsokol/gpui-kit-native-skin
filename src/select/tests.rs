//! The select in a window: opening, choosing and leaving it.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::{OPTION_SELECTOR, Select, TRIGGER_SELECTOR};
use crate::{Skin, set_skin};

const FRUITS: [(u8, &str); 3] = [(1, "Apple"), (2, "Banana"), (3, "Cherry")];

struct Harness {
    disabled: bool,
    selected: u8,
    changes: Rc<RefCell<Vec<u8>>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div().size(px(400.)).pt(px(150.)).pl(px(50.)).child(
            Select::new("fruit")
                .options(FRUITS)
                .selected(self.selected)
                .disabled(self.disabled)
                .accessibility_label("Fruit")
                .on_change(move |value, _, cx| {
                    view.update(cx, |harness, cx| {
                        harness.selected = *value;
                        harness.changes.borrow_mut().push(*value);
                        cx.notify();
                    });
                }),
        )
    }
}

fn open_window(
    cx: &mut TestAppContext,
    skin: Skin,
    disabled: bool,
) -> (&mut VisualTestContext, Rc<RefCell<Vec<u8>>>) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let changes = Rc::new(RefCell::new(Vec::new()));
    let harness_changes = changes.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        disabled,
        selected: 1,
        changes: harness_changes,
    });
    draw(cx);
    (cx, changes)
}

/// Draws twice: a popup places itself with the bounds of the frame before.
fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

fn option(index: usize) -> &'static str {
    Box::leak(format!("{OPTION_SELECTOR}-{index}").into_boxed_str())
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(option(0)).is_some()
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    draw(cx);
}

#[gpui::test]
fn a_click_opens_the_list_and_another_chooses(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Adwaita, false);
    assert!(!is_open(cx));
    click(cx, TRIGGER_SELECTOR);
    assert!(is_open(cx));
    click(cx, option(2));
    assert!(!is_open(cx));
    assert_eq!(*changes.borrow(), [3]);
}

#[gpui::test]
fn choosing_the_same_value_changes_nothing(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Adwaita, false);
    click(cx, TRIGGER_SELECTOR);
    click(cx, option(0));
    assert!(!is_open(cx));
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn the_keyboard_opens_moves_and_chooses(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Windows, false);
    cx.update(Window::focus_next);
    draw(cx);
    press(cx, "enter");
    assert!(is_open(cx));
    press(cx, "down");
    press(cx, "down");
    press(cx, "down");
    press(cx, "up");
    press(cx, "enter");
    assert!(!is_open(cx));
    assert_eq!(*changes.borrow(), [2]);
    // The focus is back on the trigger, so the keyboard opens the list again.
    press(cx, "down");
    assert!(is_open(cx));
}

#[gpui::test]
fn escape_closes_without_choosing(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Mac, false);
    click(cx, TRIGGER_SELECTOR);
    press(cx, "down");
    press(cx, "escape");
    assert!(!is_open(cx));
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn a_press_outside_or_on_the_trigger_closes(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Adwaita, false);
    click(cx, TRIGGER_SELECTOR);
    cx.simulate_click(point(px(390.), px(390.)), Modifiers::default());
    draw(cx);
    assert!(!is_open(cx));
    click(cx, TRIGGER_SELECTOR);
    click(cx, TRIGGER_SELECTOR);
    assert!(!is_open(cx));
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn a_disabled_select_does_not_open(cx: &mut TestAppContext) {
    let (cx, _) = open_window(cx, Skin::Adwaita, true);
    click(cx, TRIGGER_SELECTOR);
    assert!(!is_open(cx));
    cx.update(Window::focus_next);
    press(cx, "enter");
    assert!(!is_open(cx));
}
