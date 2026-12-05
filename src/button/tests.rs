//! The button in a window: what it does, and what it takes from the application.

use std::{cell::Cell, rc::Rc};

use gpui::component::{ActiveTheme as _, IconName};
use gpui::{
    Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, MouseButton,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point,
    px,
};

use super::Button;
use crate::draw::{FOCUS_RING_SELECTOR, palette};
use crate::look::look;
use crate::{Skin, set_adwaita_text_size, set_skin};

struct Harness {
    disabled: bool,
    clicks: Rc<Cell<usize>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let clicks = self.clicks.clone();
        div().size(px(200.)).child(
            Button::new("button")
                .icon(IconName::Check)
                .label("OK")
                .tooltip("Confirm")
                .disabled(self.disabled)
                .w(px(100.))
                .on_click(move |_, _, _| clicks.set(clicks.get() + 1)),
        )
    }
}

fn open(cx: &mut TestAppContext, disabled: bool) -> (&mut VisualTestContext, Rc<Cell<usize>>) {
    cx.update(gpui::init);
    let clicks = Rc::new(Cell::new(0));
    let harness_clicks = clicks.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        disabled,
        clicks: harness_clicks,
    });
    draw(cx);
    (cx, clicks)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.update(|window, cx| window.draw(cx).clear(cx));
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
fn a_click_calls_the_handler(cx: &mut TestAppContext) {
    let (cx, clicks) = open(cx, false);
    cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
    assert_eq!(clicks.get(), 1);
}

#[gpui::test]
fn enter_and_space_activate_the_focused_button(cx: &mut TestAppContext) {
    let (cx, clicks) = open(cx, false);
    tab(cx);
    press(cx, "enter");
    press(cx, "space");
    assert_eq!(clicks.get(), 2);
}

#[gpui::test]
fn a_disabled_button_does_nothing(cx: &mut TestAppContext) {
    let (cx, clicks) = open(cx, true);
    cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
    tab(cx);
    cx.update(|window, cx| assert!(window.focused(cx).is_none()));
    press(cx, "enter");
    assert_eq!(clicks.get(), 0);
}

#[gpui::test]
fn the_focus_ring_is_for_the_keyboard_alone(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, false);
    cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
    draw(cx);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none());
    tab(cx);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some());
}

#[gpui::test]
fn the_look_follows_the_theme_and_the_skins(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, Skin::Adwaita);
        let primary = Button::new("primary").primary();
        assert_eq!(primary.look(cx).rest.background, cx.theme().primary);
        assert_eq!(primary.look(cx).metrics.radius, 9.);

        let own = Button::new("own").skin(Skin::Windows);
        assert_eq!(own.look(cx).metrics.radius, 4.);

        set_adwaita_text_size(cx, Some(px(14.)));
        assert_eq!(primary.look(cx).metrics.text_size, 14.);
        assert_eq!(own.look(cx).metrics.text_size, 14.);
        let adwaita = Button::new("adwaita");
        set_adwaita_text_size(cx, Some(px(18.)));
        assert_eq!(adwaita.look(cx).metrics.text_size, 18.);
        // Windows keeps its own size.
        assert_eq!(own.look(cx).metrics.text_size, 14.);
    });
}

#[gpui::test]
fn the_second_line_of_windows_goes_while_the_button_is_pressed(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, false);
    cx.update(|window, cx| {
        set_skin(cx, Skin::Windows);
        window.refresh();
    });
    draw(cx);
    let line = cx.update(|_, cx| look(Skin::Windows, false, palette(cx)).edge);
    let (_, line) = line.unwrap();
    let painted = |cx: &mut VisualTestContext| {
        cx.update(|window, _| {
            window
                .painted_quads()
                .iter()
                .any(|quad| quad.border_color == line)
        })
    };
    let at = point(px(10.), px(10.));
    cx.simulate_mouse_move(at, None, Modifiers::default());
    draw(cx);
    assert!(painted(cx));
    cx.simulate_mouse_down(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(!painted(cx));
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    draw(cx);
    assert!(painted(cx));
}
