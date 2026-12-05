//! The check box in a window: checking with the pointer and the keyboard.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};

use super::{BOX_SELECTOR, CHECK_SELECTOR, Checkbox, DASH_SELECTOR, LABEL_SELECTOR};
use crate::draw::FOCUS_RING_SELECTOR;
use crate::{Button, Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

struct Harness {
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    changes: Rc<RefCell<Vec<bool>>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div()
            .size(px(400.))
            .p(px(20.))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(20.))
            .child(
                Checkbox::new("mail")
                    .checked(self.checked)
                    .indeterminate(self.indeterminate)
                    .disabled(self.disabled)
                    .label("Mail")
                    .on_change(move |checked, _, cx| {
                        view.update(cx, |harness, cx| {
                            harness.checked = *checked;
                            harness.indeterminate = false;
                            harness.changes.borrow_mut().push(*checked);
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
    disabled: bool,
) -> (
    gpui::Entity<Harness>,
    &mut VisualTestContext,
    Rc<RefCell<Vec<bool>>>,
) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let changes = Rc::new(RefCell::new(Vec::new()));
    let harness_changes = changes.clone();
    let (view, cx) = cx.add_window_view(move |_, _| Harness {
        checked: false,
        indeterminate: false,
        disabled,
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

/// Whether a check mark and a dash are drawn.
fn marks(cx: &mut VisualTestContext) -> (bool, bool) {
    (
        cx.debug_bounds(CHECK_SELECTOR).is_some(),
        cx.debug_bounds(DASH_SELECTOR).is_some(),
    )
}

#[gpui::test]
fn a_click_on_the_box_or_the_label_checks_once(cx: &mut TestAppContext) {
    let (_, cx, changes) = open_window(cx, Skin::Adwaita, false);
    click(cx, BOX_SELECTOR);
    click(cx, LABEL_SELECTOR);
    assert_eq!(*changes.borrow(), [true, false]);
}

#[gpui::test]
fn space_and_enter_check_the_focused_check_box(cx: &mut TestAppContext) {
    let (_, cx, changes) = open_window(cx, Skin::Mac, false);
    cx.update(Window::focus_next);
    draw(cx);
    press(cx, "space");
    press(cx, "enter");
    assert_eq!(*changes.borrow(), [true, false]);
}

#[gpui::test]
fn the_applications_value_is_shown_and_not_reported(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Windows, false);
    assert_eq!(marks(cx), (false, false));
    for (checked, indeterminate, shown) in [
        (true, false, (true, false)),
        (false, true, (false, true)),
        // A dash wins over the check mark.
        (true, true, (false, true)),
        (false, false, (false, false)),
    ] {
        view.update(cx, |harness, cx| {
            harness.checked = checked;
            harness.indeterminate = indeterminate;
            cx.notify();
        });
        draw(cx);
        assert_eq!(marks(cx), shown, "{checked} {indeterminate}");
    }
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn a_click_on_an_indeterminate_box_reports_true(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac, false);
    view.update(cx, |harness, cx| {
        harness.checked = true;
        harness.indeterminate = true;
        cx.notify();
    });
    draw(cx);
    click(cx, BOX_SELECTOR);
    assert_eq!(*changes.borrow(), [true]);
}

#[gpui::test]
fn a_disabled_check_box_ignores_the_pointer_and_is_skipped_by_tab(cx: &mut TestAppContext) {
    let (_, cx, changes) = open_window(cx, Skin::Windows, true);
    click(cx, BOX_SELECTOR);
    click(cx, LABEL_SELECTOR);
    press(cx, "space");
    cx.update(Window::focus_next);
    draw(cx);
    press(cx, "space");
    assert!(changes.borrow().is_empty());
    // The focus went to the button after it, whose ring shows.
    let ring = cx.debug_bounds(FOCUS_RING_SELECTOR).unwrap();
    let square = cx.debug_bounds(BOX_SELECTOR).unwrap();
    assert!(ring.top() > square.top());
}

#[gpui::test]
fn each_skin_has_a_box_of_its_own_size(cx: &mut TestAppContext) {
    let (_, cx, _) = open_window(cx, Skin::Mac, false);
    for (skin, side) in SKINS.into_iter().zip([16., 20., 20.]) {
        cx.update(|_, cx| set_skin(cx, skin));
        draw(cx);
        let square = cx.debug_bounds(BOX_SELECTOR).unwrap();
        assert_eq!(square.size.width, px(side), "{skin:?}");
        assert_eq!(square.size.height, px(side), "{skin:?}");
    }
}

#[gpui::test]
fn the_ring_shows_for_the_keyboard_alone(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (_, cx, _) = open_window(cx, skin, false);
        cx.update(Window::focus_next);
        draw(cx);
        press(cx, "space");
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(), "{skin:?}");
        click(cx, BOX_SELECTOR);
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(), "{skin:?}");
    }
}

/// How far the ring is past the box above, and whether it takes in the label.
#[gpui::test]
fn the_ring_is_where_each_system_puts_it(cx: &mut TestAppContext) {
    for (skin, above, around_label) in [
        (Skin::Mac, 3.5, false),
        (Skin::Windows, 9., true),
        (Skin::Adwaita, 4., true),
    ] {
        let (_, cx, _) = open_window(cx, skin, false);
        cx.update(Window::focus_next);
        draw(cx);
        press(cx, "space");
        let ring = cx.debug_bounds(FOCUS_RING_SELECTOR).unwrap();
        let square = cx.debug_bounds(BOX_SELECTOR).unwrap();
        let label = cx.debug_bounds(LABEL_SELECTOR).unwrap();
        assert_eq!(square.top() - ring.top(), px(above), "{skin:?}");
        assert_eq!(ring.right() > label.right(), around_label, "{skin:?}");
    }
}
