//! Sliders in a window: choosing with the pointer and the keyboard.

use std::{cell::RefCell, rc::Rc};

use gpui::base::LayoutDirection;
use gpui::{
    Background, Bounds, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    MouseButton, ParentElement as _, Pixels, Point, Render, ScaledPixels, Styled as _,
    TestAppContext, VisualTestContext, Window, div, point, px,
};

use super::look::slider_look;
use super::{CONTROL_SELECTOR, DOT_SELECTOR, FILL_SELECTOR, Slider, THUMB_SELECTOR};
use crate::draw::{FOCUS_RING_SELECTOR, palette};
use crate::{Button, Skin, set_skin};

/// Each skin, with how far its thumb's center stays from the sides of the control.
const SKINS: [(Skin, f32); 3] = [(Skin::Mac, 10.), (Skin::Windows, 9.), (Skin::Adwaita, 14.)];
const WIDTH: f32 = 200.;

/// A slider, and a button after it.
struct Harness {
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    width: f32,
    disabled: bool,
    /// Whether the application takes the value the slider reports.
    accepts: bool,
    changes: Rc<RefCell<Vec<f32>>>,
    clicks: usize,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let after = cx.entity();
        div()
            .size(px(400.))
            .p(px(20.))
            .flex()
            .flex_col()
            .items_start()
            .gap(px(20.))
            .child(
                Slider::new("volume")
                    .value(self.value)
                    .min(self.min)
                    .max(self.max)
                    .step(self.step)
                    .disabled(self.disabled)
                    .w(px(self.width))
                    .on_change(move |value, _, cx| {
                        view.update(cx, |harness, cx| {
                            if harness.accepts {
                                harness.value = *value;
                            }
                            harness.changes.borrow_mut().push(*value);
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
    Rc<RefCell<Vec<f32>>>,
) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
        LayoutDirection::Ltr.set_global(cx);
    });
    let changes = Rc::new(RefCell::new(Vec::new()));
    let harness_changes = changes.clone();
    let (view, cx) = cx.add_window_view(move |_, _| Harness {
        value: 0.,
        min: 0.,
        max: 100.,
        step: 1.,
        width: WIDTH,
        disabled: false,
        accepts: true,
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

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).unwrap()
}

/// The point where the thumb's center stands at `share` of the way.
fn at(cx: &mut VisualTestContext, travel_inset: f32, share: f32) -> Point<Pixels> {
    let control = bounds(cx, CONTROL_SELECTOR);
    let travel = control.size.width - px(2. * travel_inset);
    point(
        control.left() + px(travel_inset) + travel * share,
        control.center().y,
    )
}

fn click(cx: &mut VisualTestContext, position: Point<Pixels>) {
    cx.simulate_click(position, Modifiers::default());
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

/// Whether the thumb's center is where `share` of the way is.
fn assert_thumb_at(cx: &mut VisualTestContext, travel_inset: f32, share: f32) {
    let expected = at(cx, travel_inset, share).x;
    let center = bounds(cx, THUMB_SELECTOR).center().x;
    assert!(
        (center - expected).abs() <= px(1.),
        "{center:?}, expected {expected:?}"
    );
}

#[gpui::test]
fn a_click_on_the_track_reports_the_value_there_on_its_step(cx: &mut TestAppContext) {
    for (skin, inset) in SKINS {
        let (view, cx, changes) = open_window(cx, skin);
        change(&view, cx, |harness| harness.step = 10.);
        let position = at(cx, inset, 0.52);
        click(cx, position);
        click(cx, position);
        assert_eq!(*changes.borrow(), [50.], "{skin:?}");
        assert_thumb_at(cx, inset, 0.5);
        let fill = bounds(cx, FILL_SELECTOR);
        assert!((fill.right() - at(cx, inset, 0.5).x).abs() <= px(1.));
    }
}

#[gpui::test]
fn a_drag_of_the_thumb_reports_each_value_once(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Adwaita);
    change(&view, cx, |harness| harness.step = 25.);
    let start = bounds(cx, THUMB_SELECTOR).center();
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(changes.borrow().is_empty());
    for share in [0.2, 0.3, 0.55, 1.5] {
        let to = at(cx, 14., share);
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        draw(cx);
    }
    cx.simulate_mouse_up(
        point(px(390.), px(390.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    draw(cx);
    assert_eq!(*changes.borrow(), [25., 50., 100.]);
    assert_thumb_at(cx, 14., 1.);
}

#[gpui::test]
fn tab_reaches_the_slider_and_the_keys_step_it(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac);
    tab(cx);
    // At the lowest value, there is nowhere to go down to.
    press(cx, "left");
    assert!(changes.borrow().is_empty());
    for key in ["right", "pageup", "end", "pagedown", "down", "home"] {
        press(cx, key);
    }
    assert_eq!(*changes.borrow(), [1., 11., 100., 90., 89., 0.]);

    // The next stop is the button after it.
    tab(cx);
    press(cx, "enter");
    view.read_with(cx, |harness, _| assert_eq!(harness.clicks, 1));
}

#[gpui::test]
fn a_click_gives_the_slider_the_keyboard(cx: &mut TestAppContext) {
    for share in [0., 0.5] {
        let (_, cx, changes) = open_window(cx, Skin::Windows);
        // At 0 the click is on the thumb itself, and changes nothing.
        let position = at(cx, 9., share);
        click(cx, position);
        changes.borrow_mut().clear();
        press(cx, "right");
        assert_eq!(*changes.borrow(), [share * 100. + 1.], "{share}");
    }
}

#[gpui::test]
fn a_disabled_slider_ignores_the_pointer_and_is_skipped_by_tab(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Adwaita);
    change(&view, cx, |harness| harness.disabled = true);
    let middle = at(cx, 14., 0.5);
    click(cx, middle);
    press(cx, "right");
    tab(cx);
    press(cx, "right");
    press(cx, "enter");
    assert!(changes.borrow().is_empty());
    view.read_with(cx, |harness, _| assert_eq!(harness.clicks, 1));
}

#[gpui::test]
fn the_applications_value_is_shown_and_not_reported(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac);
    for value in [75., 25.] {
        change(&view, cx, |harness| harness.value = value);
        assert_thumb_at(cx, 10., value / 100.);
    }
    change(&view, cx, |harness| harness.max = 50.);
    assert_thumb_at(cx, 10., 0.5);
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn a_value_the_application_does_not_take_goes_back(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac);
    change(&view, cx, |harness| harness.accepts = false);
    let middle = at(cx, 10., 0.5);
    click(cx, middle);
    assert_thumb_at(cx, 10., 0.);
    click(cx, middle);
    assert_eq!(*changes.borrow(), [50., 50.]);
}

#[gpui::test]
fn numbers_that_make_no_range_are_taken_without_harm(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac);
    for (value, min, max, step, share) in [
        (f32::NAN, 0., 100., 1., 0.),
        (500., 0., 100., 1., 1.),
        (-500., 0., 100., f32::NAN, 0.),
        (50., f32::NAN, f32::INFINITY, -1., 0.5),
        (50., 10., 0., 1., 0.),
    ] {
        change(&view, cx, |harness| {
            harness.value = value;
            harness.min = min;
            harness.max = max;
            harness.step = step;
        });
        assert_thumb_at(cx, 10., share);
    }
    // The last range holds one value.
    tab(cx);
    press(cx, "right");
    press(cx, "end");
    let middle = at(cx, 10., 0.5);
    click(cx, middle);
    assert!(changes.borrow().iter().all(|value| value.is_finite()));
}

#[gpui::test]
fn a_slider_without_room_reports_no_value_that_is_not_a_number(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Adwaita);
    change(&view, cx, |harness| harness.width = 10.);
    let center = bounds(cx, CONTROL_SELECTOR).center();
    click(cx, center);
    assert!(changes.borrow().iter().all(|value| value.is_finite()));
}

#[gpui::test]
fn the_ring_shows_for_the_keyboard_alone(cx: &mut TestAppContext) {
    for (skin, inset) in SKINS {
        let (_, cx, _) = open_window(cx, skin);
        tab(cx);
        press(cx, "right");
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(), "{skin:?}");
        let middle = at(cx, inset, 0.5);
        click(cx, middle);
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(), "{skin:?}");
    }
}

#[gpui::test]
fn each_skin_has_a_height_and_a_thumb_of_its_own(cx: &mut TestAppContext) {
    let (_, cx, _) = open_window(cx, Skin::Mac);
    let sizes = [(24., 20., 16.), (32., 22., 22.), (28., 20., 20.)];
    for ((skin, _), (height, width, tall)) in SKINS.into_iter().zip(sizes) {
        cx.update(|_, cx| set_skin(cx, skin));
        draw(cx);
        let control = bounds(cx, CONTROL_SELECTOR);
        let knob = bounds(cx, THUMB_SELECTOR);
        assert_eq!(control.size.height, px(height), "{skin:?}");
        assert_eq!(control.size.width, px(WIDTH), "{skin:?}");
        assert_eq!(knob.size.width, px(width), "{skin:?}");
        assert_eq!(knob.size.height, px(tall), "{skin:?}");
        assert_eq!(knob.center().y, control.center().y, "{skin:?}");
        assert_eq!(
            cx.debug_bounds(DOT_SELECTOR).is_some(),
            skin == Skin::Windows
        );
    }
}

/// Whether the outer line of the Mac's glass is painted.
fn rim_painted(cx: &mut VisualTestContext) -> bool {
    cx.update(|window, cx| {
        let color = slider_look(Skin::Mac, palette(cx))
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
    let (_, cx, _) = open_window(cx, Skin::Mac);
    let at_rest = bounds(cx, THUMB_SELECTOR);
    assert!(!rim_painted(cx));
    cx.simulate_mouse_down(at_rest.center(), MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(rim_painted(cx));
    let glass = bounds(cx, THUMB_SELECTOR);
    assert_eq!((glass.size.width, glass.size.height), (px(25.), px(20.)));
    // Layout rounds to whole pixels of the screen.
    assert!((glass.center().x - at_rest.center().x).abs() <= px(0.5));
    assert_eq!(glass.center().y, at_rest.center().y);

    cx.simulate_mouse_up(at_rest.center(), MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_eq!(bounds(cx, THUMB_SELECTOR).size, at_rest.size);
    assert!(!rim_painted(cx));
}

#[gpui::test]
fn the_windows_dot_grows_under_the_pointer_and_shrinks_when_pressed(cx: &mut TestAppContext) {
    let (view, cx, _) = open_window(cx, Skin::Windows);
    change(&view, cx, |harness| harness.value = 50.);
    let center = bounds(cx, THUMB_SELECTOR).center();
    let assert_dot = |cx: &mut VisualTestContext, size: f32| {
        let width = bounds(cx, DOT_SELECTOR).size.width;
        assert!((width - px(size)).abs() <= px(0.5), "{width:?}, {size}");
    };
    assert_dot(cx, 10.32);
    cx.simulate_mouse_move(center, None, Modifiers::default());
    draw(cx);
    assert_dot(cx, 14.);
    cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_dot(cx, 8.52);
    cx.simulate_mouse_up(
        point(px(390.), px(390.)),
        MouseButton::Left,
        Modifiers::default(),
    );
    cx.simulate_mouse_move(point(px(390.), px(390.)), None, Modifiers::default());
    draw(cx);
    assert_dot(cx, 10.32);
}

/// The background painted over exactly the bounds of the element found by `selector`.
fn painted(cx: &mut VisualTestContext, selector: &'static str) -> Background {
    let expected = bounds(cx, selector);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let close = |scaled: ScaledPixels, plain: Pixels| {
            (scaled.as_f32() / scale - f32::from(plain)).abs() <= 0.5
        };
        window
            .painted_quads()
            .into_iter()
            .find(|quad| {
                close(quad.bounds.origin.x, expected.origin.x)
                    && close(quad.bounds.origin.y, expected.origin.y)
                    && close(quad.bounds.size.width, expected.size.width)
                    && close(quad.bounds.size.height, expected.size.height)
            })
            .map(|quad| quad.background)
            .unwrap()
    })
}

#[gpui::test]
fn the_windows_dot_has_the_color_of_the_filled_part_in_every_state(cx: &mut TestAppContext) {
    let (view, cx, _) = open_window(cx, Skin::Windows);
    change(&view, cx, |harness| harness.value = 50.);
    let assert_same = |cx: &mut VisualTestContext, state: &str| {
        let dot = painted(cx, DOT_SELECTOR);
        assert_eq!(dot, painted(cx, FILL_SELECTOR), "{state}");
        dot
    };
    let rest = assert_same(cx, "rest");

    // Over the control, away from the thumb.
    let aside = at(cx, 9., 0.1);
    cx.simulate_mouse_move(aside, None, Modifiers::default());
    draw(cx);
    let hover = assert_same(cx, "over the control");
    assert_ne!(hover, rest);

    let center = bounds(cx, THUMB_SELECTOR).center();
    cx.simulate_mouse_move(center, None, Modifiers::default());
    draw(cx);
    assert_eq!(assert_same(cx, "over the thumb"), hover);

    cx.simulate_mouse_down(center, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_ne!(assert_same(cx, "pressed"), hover);
    cx.simulate_mouse_up(center, MouseButton::Left, Modifiers::default());

    change(&view, cx, |harness| harness.disabled = true);
    assert_ne!(assert_same(cx, "disabled"), rest);
}

#[gpui::test]
fn a_press_on_the_track_goes_on_as_a_drag(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Windows);
    change(&view, cx, |harness| harness.step = 25.);
    let from = at(cx, 9., 0.25);
    cx.simulate_mouse_down(from, MouseButton::Left, Modifiers::default());
    draw(cx);
    // The first move only starts the drag, as GPUI drags go.
    for share in [0.27, 0.5, 0.75] {
        let to = at(cx, 9., share);
        cx.simulate_mouse_move(to, MouseButton::Left, Modifiers::default());
        draw(cx);
    }
    assert_eq!(*changes.borrow(), [25., 50., 75.]);

    // Let go outside the control: the slider is at rest again.
    let outside = point(px(390.), px(390.));
    cx.simulate_mouse_move(outside, MouseButton::Left, Modifiers::default());
    draw(cx);
    cx.simulate_mouse_up(outside, MouseButton::Left, Modifiers::default());
    cx.simulate_mouse_move(outside, None, Modifiers::default());
    draw(cx);
    let dot = bounds(cx, DOT_SELECTOR).size.width;
    assert!((dot - px(10.32)).abs() <= px(0.5), "{dot:?}");
}

#[gpui::test]
fn a_right_to_left_layout_starts_the_track_on_the_right(cx: &mut TestAppContext) {
    let (view, cx, changes) = open_window(cx, Skin::Mac);
    cx.update(|_, cx| LayoutDirection::Rtl.set_global(cx));
    change(&view, cx, |harness| harness.value = 25.);
    // A quarter of the way from the right.
    assert_thumb_at(cx, 10., 0.75);
    let fill = bounds(cx, FILL_SELECTOR);
    // The Mac's track ends 8 px inside the control.
    assert_eq!(fill.right(), bounds(cx, CONTROL_SELECTOR).right() - px(8.));
    let left = at(cx, 10., 0.);
    click(cx, left);
    assert_eq!(*changes.borrow(), [100.]);
}
