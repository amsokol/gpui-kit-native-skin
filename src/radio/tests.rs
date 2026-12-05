//! Radio buttons in a window: choosing with the pointer and the keyboard.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Background, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point,
    px,
};

use super::look::radio_look;
use super::{CIRCLE_SELECTOR, DOT_SELECTOR, LABEL_SELECTOR, Radio, RadioGroup};
use crate::draw::{FOCUS_RING_SELECTOR, palette};
use crate::{Button, Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

/// A group of three, and a button after it.
struct Harness {
    selected: Option<usize>,
    /// The one button of the group that is disabled.
    disabled_item: Option<usize>,
    disabled: bool,
    changes: Rc<RefCell<Vec<usize>>>,
    clicks: usize,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let after = cx.entity();
        let radios = ["One", "Two", "Three"]
            .into_iter()
            .enumerate()
            .map(|(index, name)| Radio::from(name).disabled(self.disabled_item == Some(index)));
        div()
            .size(px(400.))
            .p(px(20.))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(20.))
            .child(
                RadioGroup::new("count")
                    .children(radios)
                    .selected_index(self.selected)
                    .disabled(self.disabled)
                    .on_change(move |index, _, cx| {
                        view.update(cx, |harness, cx| {
                            harness.selected = Some(*index);
                            harness.changes.borrow_mut().push(*index);
                            cx.notify();
                        });
                    }),
            )
            .child(
                Button::new("after")
                    .label("After")
                    .on_click(move |_, _, cx| {
                        after.update(cx, |harness, _| harness.clicks += 1);
                    }),
            )
    }
}

fn open_window(
    cx: &mut TestAppContext,
    skin: Skin,
) -> (
    gpui::Entity<Harness>,
    &mut VisualTestContext,
    Rc<RefCell<Vec<usize>>>,
) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let changes = Rc::new(RefCell::new(Vec::new()));
    let harness_changes = changes.clone();
    let (view, cx) = cx.add_window_view(move |_, _| Harness {
        selected: None,
        disabled_item: None,
        disabled: false,
        changes: harness_changes,
        clicks: 0,
    });
    draw(cx);
    (view, cx, changes)
}

fn change(
    view: &gpui::Entity<Harness>,
    cx: &mut VisualTestContext,
    update: impl FnOnce(&mut Harness),
) {
    view.update(cx, |harness, cx| {
        update(harness);
        cx.notify();
    });
    draw(cx);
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

fn tab(cx: &mut VisualTestContext) {
    cx.update(Window::focus_next);
    draw(cx);
}

// The selectors of the circle, dot and label are the same for every button of the group,
// so they find the last one drawn.

#[gpui::test]
fn a_click_on_the_circle_or_the_label_reports_the_index_once(cx: &mut TestAppContext) {
    for selector in [CIRCLE_SELECTOR, LABEL_SELECTOR] {
        let (_, cx, changes) = open_window(cx, Skin::Adwaita);
        click(cx, selector);
        // It is checked now: another click reports nothing.
        click(cx, selector);
        assert_eq!(*changes.borrow(), [2], "{selector}");
    }
}

#[gpui::test]
fn tab_enters_on_the_checked_button_and_arrows_skip_and_wrap(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac);
    change(&view, cx, |harness| {
        harness.selected = Some(2);
        harness.disabled_item = Some(1);
    });
    tab(cx);
    press(cx, "down");
    press(cx, "down");
    press(cx, "up");
    assert_eq!(*changes.borrow(), [0, 2, 0]);

    // The group is one stop: the next one is the button after it.
    tab(cx);
    press(cx, "enter");
    view.read_with(cx, |harness, _| assert_eq!(harness.clicks, 1));
}

#[gpui::test]
fn with_nothing_checked_tab_enters_on_the_first_enabled_button(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Windows);
    change(&view, cx, |harness| harness.disabled_item = Some(0));
    tab(cx);
    assert!(changes.borrow().is_empty());
    press(cx, "space");
    assert_eq!(*changes.borrow(), [1]);
}

#[gpui::test]
fn a_disabled_group_ignores_the_pointer_and_is_skipped_by_tab(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Adwaita);
    change(&view, cx, |harness| harness.disabled = true);
    click(cx, CIRCLE_SELECTOR);
    click(cx, LABEL_SELECTOR);
    press(cx, "space");
    tab(cx);
    press(cx, "down");
    press(cx, "enter");
    assert!(changes.borrow().is_empty());
    view.read_with(cx, |harness, _| assert_eq!(harness.clicks, 1));
}

#[gpui::test]
fn the_applications_value_is_shown_and_not_reported(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac);
    assert!(cx.debug_bounds(DOT_SELECTOR).is_none());
    change(&view, cx, |harness| harness.selected = Some(0));
    assert!(cx.debug_bounds(DOT_SELECTOR).is_some());
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn each_skin_has_a_circle_and_a_dot_of_its_own_size(cx: &mut TestAppContext) {
    let (view, cx, _) = open_window(cx, Skin::Mac);
    change(&view, cx, |harness| harness.selected = Some(2));
    // The Mac's dot of 4.8 px is snapped to whole pixels.
    for (skin, sizes) in SKINS.into_iter().zip([(16., 5.), (20., 12.), (20., 8.)]) {
        cx.update(|_, cx| set_skin(cx, skin));
        draw(cx);
        let circle = cx.debug_bounds(CIRCLE_SELECTOR).unwrap();
        let dot = cx.debug_bounds(DOT_SELECTOR).unwrap();
        assert_eq!(
            (circle.size.width, dot.size.width),
            (px(sizes.0), px(sizes.1)),
            "{skin:?}"
        );
        assert_eq!(dot.center(), circle.center(), "{skin:?}");
    }
}

#[gpui::test]
fn an_empty_circle_of_windows_shows_a_dot_while_pressed(cx: &mut TestAppContext) {
    let (_, cx, _) = open_window(cx, Skin::Windows);
    // The first button of the group, which none is chosen in.
    let circle = cx.debug_bounds(CIRCLE_SELECTOR).unwrap();
    let look = cx.update(|_, cx| radio_look(Skin::Windows, true, palette(cx)));
    let size = look.pressed_empty_dot.unwrap();
    let color = Background::from(look.circle.on.rest.mark);
    // A quad of the dot's width and color within the circle.
    let painted = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            let scale = window.scale_factor();
            window.painted_quads().iter().any(|quad| {
                let left = quad.bounds.origin.x.as_f32() / scale;
                let top = quad.bounds.origin.y.as_f32() / scale;
                quad.background == color
                    && (quad.bounds.size.width.as_f32() / scale - size).abs() <= 1.
                    && circle.contains(&point(px(left + 1.), px(top + 1.)))
            })
        })
    };
    cx.simulate_mouse_move(circle.center(), None, Modifiers::default());
    draw(cx);
    assert!(!painted(cx));
    cx.simulate_mouse_down(circle.center(), MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(painted(cx));
    // Let go elsewhere, so that nothing is chosen.
    cx.simulate_mouse_up(
        point(px(300.), px(300.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    draw(cx);
    assert!(!painted(cx));
}

#[gpui::test]
fn the_windows_dot_grows_under_the_pointer_and_shrinks_when_pressed(cx: &mut TestAppContext) {
    let (view, cx, _) = open_window(cx, Skin::Windows);
    change(&view, cx, |harness| harness.selected = Some(2));
    let at = cx.debug_bounds(CIRCLE_SELECTOR).unwrap().center();
    let width = |cx: &mut VisualTestContext| cx.debug_bounds(DOT_SELECTOR).unwrap().size.width;
    cx.simulate_mouse_move(at, None, Modifiers::default());
    draw(cx);
    assert_eq!(width(cx), px(14.));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_eq!(width(cx), px(10.));
    cx.simulate_mouse_up(
        point(px(300.), px(300.)),
        MouseButton::Left,
        Modifiers::default(),
    );
}

#[gpui::test]
fn the_ring_shows_for_the_keyboard_alone(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (_, cx, _) = open_window(cx, skin);
        tab(cx);
        press(cx, "space");
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(), "{skin:?}");
        click(cx, CIRCLE_SELECTOR);
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(), "{skin:?}");
    }
}

// The two tests below draw nothing themselves: only what the window asks for is drawn, as
// in an application at rest. Drawing here would hide a tab stop that is one frame late.

#[gpui::test]
fn the_first_tab_enters_a_group_just_shown(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let harness_changes = changes.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        selected: None,
        disabled_item: None,
        disabled: false,
        changes: harness_changes,
        clicks: 0,
    });
    cx.run_until_parked();
    cx.update(Window::focus_next);
    cx.run_until_parked();
    press(cx, "space");
    assert_eq!(*changes.borrow(), [0]);
}

#[gpui::test]
fn tab_enters_on_a_button_the_application_has_just_checked(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac);
    view.update(cx, |harness, cx| {
        harness.selected = Some(2);
        cx.notify();
    });
    cx.run_until_parked();
    cx.update(Window::focus_next);
    cx.run_until_parked();
    // From the third button, round to the first.
    press(cx, "down");
    assert_eq!(*changes.borrow(), [0]);
}

/// A radio button without a group.
struct Alone {
    changes: Rc<RefCell<Vec<bool>>>,
}

impl Render for Alone {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let changes = self.changes.clone();
        div()
            .size(px(400.))
            .flex()
            .child(Radio::new("alone").label("Alone").on_change(
                move |checked: &bool, _: &mut Window, _: &mut gpui::App| {
                    changes.borrow_mut().push(*checked);
                },
            ))
    }
}

#[gpui::test]
fn a_button_without_a_group_reports_true(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let changes = Rc::new(RefCell::new(Vec::new()));
    let alone = changes.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Alone { changes: alone });
    draw(cx);
    click(cx, CIRCLE_SELECTOR);
    tab(cx);
    press(cx, "space");
    assert_eq!(*changes.borrow(), [true, true]);
}
