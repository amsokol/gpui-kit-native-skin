//! The number field in a window: its buttons, its keys and its range.

use gpui::base::input::InputState;
use gpui::{
    AppContext as _, Context, Entity, Focusable as _, IntoElement, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};

use super::{DECREMENT_SELECTOR, INCREMENT_SELECTOR, NumberInput};
use crate::input::FIELD_SELECTOR;
use crate::{Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

struct Harness {
    state: Entity<InputState>,
    disabled: bool,
    stepper: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size(px(300.)).child(
            NumberInput::new(&self.state)
                .disabled(self.disabled)
                .stepper(self.stepper)
                .w(px(200.)),
        )
    }
}

/// A window with a number from 0 to 3 that holds `value`.
fn open<'a>(
    cx: &'a mut TestAppContext,
    skin: Skin,
    value: &'static str,
    disabled: bool,
    stepper: bool,
) -> (&'a mut VisualTestContext, Entity<InputState>) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let (view, cx) = cx.add_window_view(move |window, cx| Harness {
        state: cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(value)
                .min(0.)
                .max(3.)
        }),
        disabled,
        stepper,
    });
    cx.update(|window, _| window.activate_window());
    draw(cx);
    let state = view.read_with(cx, |harness, _| harness.state.clone());
    (cx, state)
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let button = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(button.center(), Modifiers::default());
    draw(cx);
}

fn value(cx: &mut VisualTestContext, state: &Entity<InputState>) -> String {
    state.read_with(cx, |state, _| state.value().to_string())
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<InputState>) -> bool {
    cx.update(|window, cx| state.focus_handle(cx).is_focused(window))
}

#[gpui::test]
fn the_buttons_step_the_value_within_its_range(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, state) = open(cx, skin, "2", false, true);
        click(cx, INCREMENT_SELECTOR);
        assert_eq!(value(cx, &state), "3", "{skin:?}");
        assert!(is_focused(cx, &state), "{skin:?}");
        click(cx, INCREMENT_SELECTOR);
        assert_eq!(value(cx, &state), "3", "{skin:?}");
        for expected in ["2", "1", "0", "0"] {
            click(cx, DECREMENT_SELECTOR);
            assert_eq!(value(cx, &state), expected, "{skin:?}");
        }
    }
}

#[gpui::test]
fn up_and_down_step_the_value_without_buttons_too(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Adwaita, "1", false, false);
    assert!(cx.debug_bounds(INCREMENT_SELECTOR).is_none());
    assert!(cx.debug_bounds(DECREMENT_SELECTOR).is_none());
    cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
    draw(cx);
    cx.simulate_keystrokes("up up");
    draw(cx);
    assert_eq!(value(cx, &state), "3");
    cx.simulate_keystrokes("down");
    draw(cx);
    assert_eq!(value(cx, &state), "2");
}

#[gpui::test]
fn a_disabled_field_does_not_step(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, state) = open(cx, skin, "1", true, true);
        click(cx, INCREMENT_SELECTOR);
        click(cx, DECREMENT_SELECTOR);
        assert_eq!(value(cx, &state), "1", "{skin:?}");
        assert!(!is_focused(cx, &state), "{skin:?}");
    }
}

#[gpui::test]
fn each_skin_places_the_buttons_its_own_way(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Mac, "1", false, true);
    for skin in SKINS {
        cx.update(|window, cx| {
            set_skin(cx, skin);
            window.refresh();
        });
        draw(cx);
        let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
        let up = cx.debug_bounds(INCREMENT_SELECTOR).unwrap();
        let down = cx.debug_bounds(DECREMENT_SELECTOR).unwrap();
        match skin {
            Skin::Mac => {
                assert!(up.left() >= field.right(), "beside the field");
                assert!(down.top() >= up.bottom(), "one over the other");
                assert_eq!(down.right() - field.left(), px(200.));
            }
            Skin::Windows => {
                assert!(up.right() <= down.left(), "up comes first");
                assert!(down.right() <= field.right(), "in the field");
                assert_eq!((up.size.width, up.size.height), (px(32.), px(24.)));
            }
            Skin::Adwaita => {
                assert!(down.right() <= up.left(), "down comes first");
                assert_eq!(up.right(), field.right());
                assert_eq!(up.size.height, field.size.height);
            }
        }
    }
}
