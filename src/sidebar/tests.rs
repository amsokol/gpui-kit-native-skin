//! The sidebar in a window: choosing with the pointer and the keyboard.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};

use super::{ITEM_SELECTOR, Sidebar};
use crate::draw::FOCUS_RING_SELECTOR;
use crate::{Button, Skin, set_skin};

const PAGES: [(u8, &str); 3] = [(1, "One"), (2, "Two"), (3, "Three")];

struct Harness {
    selected: u8,
    changes: Rc<RefCell<Vec<u8>>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div()
            .size(px(400.))
            .flex()
            .child(
                Sidebar::new("pages")
                    .items(PAGES)
                    .selected(self.selected)
                    .w(px(200.))
                    .on_change(move |value, _, cx| {
                        view.update(cx, |harness, cx| {
                            harness.selected = *value;
                            harness.changes.borrow_mut().push(*value);
                            cx.notify();
                        });
                    }),
            )
            .child(Button::new("after").label("After"))
    }
}

fn open_window(
    cx: &mut TestAppContext,
    skin: Skin,
) -> (
    gpui::Entity<Harness>,
    &mut VisualTestContext,
    Rc<RefCell<Vec<u8>>>,
) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let changes = Rc::new(RefCell::new(Vec::new()));
    let harness_changes = changes.clone();
    let (view, cx) = cx.add_window_view(move |_, _| Harness {
        selected: 1,
        changes: harness_changes,
    });
    draw(cx);
    (view, cx, changes)
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn item(index: usize) -> &'static str {
    Box::leak(format!("{ITEM_SELECTOR}-{index}").into_boxed_str())
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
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
fn a_click_chooses_an_item_once(cx: &mut TestAppContext) {
    let (_, cx, changes) = open_window(cx, Skin::Adwaita);
    click(cx, item(0));
    assert!(changes.borrow().is_empty(), "it is the current one already");
    click(cx, item(2));
    click(cx, item(2));
    assert_eq!(*changes.borrow(), [3]);
}

#[gpui::test]
fn the_arrows_choose_and_stop_at_the_ends(cx: &mut TestAppContext) {
    let (_, cx, changes) = open_window(cx, Skin::Mac);
    click(cx, item(0));
    for key in ["up", "down", "down", "down", "up"] {
        press(cx, key);
    }
    assert_eq!(*changes.borrow(), [2, 3, 2]);
}

#[gpui::test]
fn the_applications_choice_is_shown_and_not_reported(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Windows);
    click(cx, item(1));
    view.update(cx, |harness, cx| {
        harness.selected = 1;
        cx.notify();
    });
    draw(cx);
    assert_eq!(*changes.borrow(), [2]);
    // The arrows go on from the item the application chose.
    press(cx, "down");
    assert_eq!(*changes.borrow(), [2, 2]);
}

#[gpui::test]
fn the_mac_draws_a_ring_for_the_keyboard(cx: &mut TestAppContext) {
    let (_, cx, _) = open_window(cx, Skin::Mac);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none());
    cx.update(Window::focus_next);
    draw(cx);
    press(cx, "down");
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some());
}

#[gpui::test]
fn tab_reaches_the_sidebar_and_leaves_it_both_ways(cx: &mut TestAppContext) {
    let (_, cx, changes) = open_window(cx, Skin::Adwaita);
    cx.update(Window::focus_next);
    draw(cx);
    press(cx, "down");
    assert_eq!(*changes.borrow(), [2]);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some());

    // To the button after it, where the arrows do nothing to the sidebar.
    cx.update(Window::focus_next);
    draw(cx);
    press(cx, "down");
    assert_eq!(*changes.borrow(), [2]);

    // Back into the sidebar, and out of it the other way, to the button again.
    cx.update(Window::focus_prev);
    draw(cx);
    press(cx, "down");
    assert_eq!(*changes.borrow(), [2, 3]);
    cx.update(Window::focus_prev);
    draw(cx);
    press(cx, "up");
    assert_eq!(*changes.borrow(), [2, 3]);
}

#[gpui::test]
fn with_nothing_chosen_down_takes_the_first_item(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Adwaita);
    // No item has this value.
    view.update(cx, |harness, cx| {
        harness.selected = 0;
        cx.notify();
    });
    draw(cx);
    cx.update(Window::focus_next);
    // A key that chooses nothing, so that the keyboard was the last input.
    press(cx, "shift");
    let ring = cx.debug_bounds(FOCUS_RING_SELECTOR).unwrap();
    let first = cx.debug_bounds(item(0)).unwrap();
    assert!(ring.contains(&first.center()));
    press(cx, "down");
    assert_eq!(*changes.borrow(), [1]);
}
