//! The field in a window: typing, focus, and what it takes from the application.

use gpui::base::input::InputState;
use gpui::{
    AppContext as _, Context, Entity, Focusable as _, Hsla, IntoElement, Modifiers,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point,
    px,
};

use super::{FIELD_SELECTOR, Input};
use crate::draw::{FOCUS_RING_SELECTOR, palette};
use crate::input::look::input_look;
use crate::{Skin, set_adwaita_text_size, set_skin};

struct Harness {
    state: Entity<InputState>,
    disabled: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size(px(300.))
            .child(Input::new(&self.state).disabled(self.disabled).w(px(200.)))
    }
}

fn open(
    cx: &mut TestAppContext,
    skin: Skin,
    disabled: bool,
) -> (&mut VisualTestContext, Entity<InputState>) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let (view, cx) = cx.add_window_view(move |window, cx| Harness {
        state: cx.new(|cx| InputState::new(window, cx).placeholder("Name")),
        disabled,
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

/// Clicks `from_left` pixels from the field's left edge, halfway down it.
fn click(cx: &mut VisualTestContext, from_left: f32) {
    let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
    let place = point(field.left() + px(from_left), field.center().y);
    cx.simulate_click(place, Modifiers::default());
    draw(cx);
}

fn type_text(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    draw(cx);
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<InputState>) -> bool {
    cx.update(|window, cx| state.focus_handle(cx).is_focused(window))
}

fn value(cx: &mut VisualTestContext, state: &Entity<InputState>) -> String {
    state.read_with(cx, |state, _| state.value().to_string())
}

fn border_painted(cx: &mut VisualTestContext, color: Hsla) -> bool {
    cx.update(|window, _| {
        window
            .painted_quads()
            .iter()
            .any(|quad| quad.border_color == color)
    })
}

#[gpui::test]
fn typing_changes_the_text_of_the_state(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Adwaita, false);
    assert!(!is_focused(cx, &state));
    click(cx, 100.);
    assert!(is_focused(cx, &state));
    type_text(cx, "Ada");
    assert_eq!(value(cx, &state), "Ada");
}

#[gpui::test]
fn a_press_on_the_padding_gives_focus(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Windows, false);
    click(cx, 2.);
    assert!(is_focused(cx, &state));
    type_text(cx, "a");
    assert_eq!(value(cx, &state), "a");
}

#[gpui::test]
fn a_disabled_field_takes_nothing(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Mac, true);
    for from_left in [2., 100.] {
        click(cx, from_left);
        assert!(!is_focused(cx, &state), "{from_left}");
    }
    cx.update(Window::focus_next);
    draw(cx);
    assert!(!is_focused(cx, &state), "no stop for Tab");
    type_text(cx, "a");
    assert_eq!(value(cx, &state), "");
}

#[gpui::test]
fn focus_from_the_pointer_shows_the_ring(cx: &mut TestAppContext) {
    for skin in [Skin::Mac, Skin::Adwaita] {
        let (cx, _) = open(cx, skin, false);
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(), "{skin:?}");
        click(cx, 100.);
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(), "{skin:?}");
        cx.update(Window::blur);
        draw(cx);
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(), "{skin:?}");
    }
}

#[gpui::test]
fn focus_draws_the_accent_along_the_bottom_on_windows(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Windows, false);
    let accent = cx.update(|_, cx| palette(cx).accent);
    assert!(!border_painted(cx, accent));
    click(cx, 100.);
    assert!(border_painted(cx, accent));
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none());
    cx.update(Window::blur);
    draw(cx);
    assert!(!border_painted(cx, accent));
}

#[gpui::test]
fn the_field_has_the_height_of_its_skin(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Mac, false);
    for skin in [Skin::Mac, Skin::Windows, Skin::Adwaita] {
        cx.update(|window, cx| {
            set_skin(cx, skin);
            window.refresh();
        });
        draw(cx);
        let height = cx.update(|_, cx| input_look(skin, palette(cx)).height);
        let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
        assert_eq!(field.size.height, px(height), "{skin:?}");
        assert_eq!(field.size.width, px(200.), "{skin:?}");
    }
}

#[gpui::test]
fn only_gnome_takes_the_application_text_size(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Adwaita, false);
    cx.update(|_, cx| {
        let size = |skin, cx: &gpui::App| Input::new(&state).skin(skin).look(cx).1.text_size;
        let skins = [Skin::Mac, Skin::Windows, Skin::Adwaita];
        let own = skins.map(|skin| size(skin, cx));
        set_adwaita_text_size(cx, Some(px(20.)));
        assert_eq!(skins.map(|skin| size(skin, cx)), [own[0], own[1], 20.]);
    });
}
