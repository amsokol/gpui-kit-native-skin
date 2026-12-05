//! The switch in a window: switching with the pointer and the keyboard.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point,
    px,
};

use super::look::switch_look;
use super::{LABEL_SELECTOR, Switch, THUMB_SELECTOR, TRACK_SELECTOR};
use crate::draw::{FOCUS_RING_SELECTOR, palette};
use crate::{Button, Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

struct Harness {
    checked: bool,
    disabled: bool,
    changes: Rc<RefCell<Vec<bool>>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div()
            .size(px(400.))
            .flex()
            .flex_col()
            .items_start()
            .child(
                Switch::new("wifi")
                    .checked(self.checked)
                    .disabled(self.disabled)
                    .label("Wi-Fi")
                    .on_change(move |checked, _, cx| {
                        view.update(cx, |harness, cx| {
                            harness.checked = *checked;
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

/// Where the thumb is from the left edge of the track, and its width.
fn thumb(cx: &mut VisualTestContext) -> (f32, f32) {
    let track = cx.debug_bounds(TRACK_SELECTOR).unwrap();
    let thumb = cx.debug_bounds(THUMB_SELECTOR).unwrap();
    (
        f32::from(thumb.left() - track.left()),
        f32::from(thumb.size.width),
    )
}

#[gpui::test]
fn a_click_on_the_track_or_the_label_switches_once(cx: &mut TestAppContext) {
    let (_, cx, changes) = open_window(cx, Skin::Adwaita, false);
    click(cx, TRACK_SELECTOR);
    click(cx, LABEL_SELECTOR);
    assert_eq!(*changes.borrow(), [true, false]);
}

#[gpui::test]
fn space_and_enter_switch_the_focused_switch(cx: &mut TestAppContext) {
    let (_, cx, changes) = open_window(cx, Skin::Mac, false);
    cx.update(Window::focus_next);
    draw(cx);
    press(cx, "space");
    press(cx, "enter");
    assert_eq!(*changes.borrow(), [true, false]);
}

#[gpui::test]
fn a_disabled_switch_ignores_the_pointer_and_is_skipped_by_tab(cx: &mut TestAppContext) {
    let (_, cx, changes) = open_window(cx, Skin::Windows, true);
    click(cx, TRACK_SELECTOR);
    click(cx, LABEL_SELECTOR);
    press(cx, "space");
    cx.update(Window::focus_next);
    draw(cx);
    press(cx, "space");
    assert!(changes.borrow().is_empty());
    // The focus went to the button after it, whose ring shows.
    let ring = cx.debug_bounds(FOCUS_RING_SELECTOR).unwrap();
    let track = cx.debug_bounds(TRACK_SELECTOR).unwrap();
    assert!(ring.top() > track.top());
}

#[gpui::test]
fn the_applications_value_is_shown_and_not_reported(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac, false);
    view.update(cx, |harness, cx| {
        harness.checked = true;
        cx.notify();
    });
    draw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(2));
    draw(cx);
    // 54 of the track, less the thumb of 32 and its 2 px from the end.
    assert_eq!(thumb(cx), (20., 32.));
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn each_skin_puts_the_thumb_at_the_start_of_its_track(cx: &mut TestAppContext) {
    let (_, cx, _) = open_window(cx, Skin::Mac, false);
    for (skin, place) in SKINS.into_iter().zip([(2., 32.), (4., 12.), (3., 20.)]) {
        cx.update(|_, cx| set_skin(cx, skin));
        draw(cx);
        cx.executor()
            .advance_clock(std::time::Duration::from_secs(2));
        draw(cx);
        assert_eq!(thumb(cx), place, "{skin:?}");
    }
}

#[gpui::test]
fn a_change_of_skin_keeps_the_thumb_in_the_track(cx: &mut TestAppContext) {
    let (view, cx, _) = open_window(cx, Skin::Adwaita, false);
    view.update(cx, |harness, cx| {
        harness.checked = true;
        cx.notify();
    });
    draw(cx);
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(2));
    draw(cx);
    cx.update(|_, cx| set_skin(cx, Skin::Mac));
    // The first frame of the new skin already has the thumb at the new track's end.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    assert_eq!(thumb(cx), (20., 32.));
}

#[gpui::test]
fn the_windows_thumb_grows_under_the_pointer_and_when_pressed(cx: &mut TestAppContext) {
    let (_, cx, _) = open_window(cx, Skin::Windows, false);
    let at = cx.debug_bounds(TRACK_SELECTOR).unwrap().center();
    cx.simulate_mouse_move(at, None, Modifiers::default());
    draw(cx);
    assert_eq!(thumb(cx), (3., 14.));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_eq!(thumb(cx), (3., 17.));
    cx.simulate_mouse_up(
        point(px(300.), px(300.)),
        MouseButton::Left,
        Modifiers::default(),
    );
}

/// Whether a line of the glass's rim is painted.
fn rim_painted(cx: &mut VisualTestContext, skin: Skin) -> bool {
    cx.update(|window, cx| {
        let color = switch_look(skin, palette(cx))
            .glass
            .and_then(|glass| glass.rim.into_iter().flatten().next())
            .map(|(color, _)| color)
            .unwrap();
        window
            .painted_quads()
            .iter()
            .any(|quad| quad.border_color == color)
    })
}

#[gpui::test]
fn the_pressed_thumb_of_the_mac_is_glass(cx: &mut TestAppContext) {
    let (_, cx, _) = open_window(cx, Skin::Mac, false);
    assert!(!rim_painted(cx, Skin::Mac));
    let at = cx.debug_bounds(TRACK_SELECTOR).unwrap().center();
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    // 50 wide around the center of the thumb of 32 that stood 2 px in.
    assert_eq!(thumb(cx), (-7., 50.));
    let glass = cx.debug_bounds(THUMB_SELECTOR).unwrap();
    let track = cx.debug_bounds(TRACK_SELECTOR).unwrap();
    assert_eq!(glass.size.height, px(31.));
    assert_eq!(glass.center().y, track.center().y);
    assert!(rim_painted(cx, Skin::Mac));

    cx.simulate_mouse_up(
        point(px(300.), px(300.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    draw(cx);
    assert_eq!(thumb(cx), (2., 32.));
    assert!(!rim_painted(cx, Skin::Mac));
}

#[gpui::test]
fn the_ring_shows_for_the_keyboard_alone(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (_, cx, _) = open_window(cx, skin, false);
        cx.update(Window::focus_next);
        draw(cx);
        press(cx, "space");
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(), "{skin:?}");
        click(cx, TRACK_SELECTOR);
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(), "{skin:?}");
    }
}
