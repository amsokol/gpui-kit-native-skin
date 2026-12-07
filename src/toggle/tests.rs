//! The toggle in a window: what it does, and what it takes from the application.

use std::{cell::RefCell, rc::Rc};

use gpui::component::ActiveTheme as _;
use gpui::{
    Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point,
    px,
};

use super::Toggle;
use crate::draw::{FOCUS_RING_SELECTOR, palette};
use crate::look::toggle_look;
use crate::{Skin, set_skin};

struct Harness {
    checked: bool,
    disabled: bool,
    changes: Rc<RefCell<Vec<bool>>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let changes = self.changes.clone();
        div().size(px(200.)).child(
            Toggle::new("toggle")
                .label("Bold")
                .tooltip("Bold text")
                .checked(self.checked)
                .disabled(self.disabled)
                .w(px(100.))
                .on_click(move |checked, _, _| changes.borrow_mut().push(*checked)),
        )
    }
}

type Changes = Rc<RefCell<Vec<bool>>>;

fn open(
    cx: &mut TestAppContext,
    checked: bool,
    disabled: bool,
) -> (&mut VisualTestContext, Changes) {
    cx.update(gpui::init);
    let changes = Changes::default();
    let harness_changes = changes.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        checked,
        disabled,
        changes: harness_changes,
    });
    draw(cx);
    (cx, changes)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    draw(cx);
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
}

/// Moves the focus as Tab does, which makes the keyboard the last input.
fn tab(cx: &mut VisualTestContext) {
    press(cx, "tab");
    cx.update(Window::focus_next);
    draw(cx);
}

#[gpui::test]
fn a_click_asks_for_the_other_value(cx: &mut TestAppContext) {
    for checked in [false, true] {
        let (cx, changes) = open(cx, checked, false);
        cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
        assert_eq!(changes.borrow().as_slice(), &[!checked]);
    }
}

#[gpui::test]
fn enter_and_space_toggle_the_focused_toggle(cx: &mut TestAppContext) {
    let (cx, changes) = open(cx, false, false);
    tab(cx);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some());
    press(cx, "enter");
    press(cx, "space");
    // The value is the application's, which has not taken the new one.
    assert_eq!(changes.borrow().as_slice(), &[true, true]);
}

#[gpui::test]
fn a_disabled_toggle_does_nothing(cx: &mut TestAppContext) {
    let (cx, changes) = open(cx, false, true);
    cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
    tab(cx);
    cx.update(|window, cx| assert!(window.focused(cx).is_none()));
    press(cx, "enter");
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn a_disabled_toggle_keeps_its_colors_under_the_pointer(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, true, true);
    cx.update(|window, cx| {
        set_skin(cx, Skin::Adwaita);
        window.refresh();
    });
    let look = cx.update(|_, cx| toggle_look(Skin::Adwaita, true, palette(cx)));
    let at = point(px(10.), px(10.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    let faded = look.disabled.background.opacity(look.disabled_opacity);
    cx.update(|window, _| {
        assert!(
            window
                .painted_quads()
                .iter()
                .any(|quad| quad.background == faded.into())
        );
    });
}

#[gpui::test]
fn the_look_follows_the_value_the_theme_and_the_skins(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, Skin::Mac);
        let on = Toggle::new("on").checked(true);
        assert_eq!(on.look(cx).rest.foreground, cx.theme().primary);
        let off = Toggle::new("off");
        assert_ne!(off.look(cx).rest, on.look(cx).rest);

        let own = Toggle::new("own").skin(Skin::Windows);
        assert_eq!(own.look(cx).metrics.radius, 4.);
    });
}
