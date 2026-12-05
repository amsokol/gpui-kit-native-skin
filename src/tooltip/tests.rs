//! The tooltip of a button in a window: when it shows and where.

use std::time::Duration;

use gpui::{
    Bounds, Context, IntoElement, Modifiers, MouseButton, ParentElement as _, Pixels, Point,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point, px, size,
};

use super::TOOLTIP_SELECTOR;
use crate::{Button, Skin, set_skin};

const LONG: &str = "A tooltip that says far more than a tooltip should, so that it cannot \
                    fit on one line of the widest tooltip of any system";

struct Harness {
    text: &'static str,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // The button is far from every edge, so that no tooltip has to flip.
        div().size_full().font_family("Around").child(
            div().absolute().left(px(400.)).top(px(300.)).child(
                Button::new("button")
                    .label("A button")
                    .tooltip(self.text)
                    .w(px(100.)),
            ),
        )
    }
}

/// On the button, which is 100 px wide and at least 22 px high.
fn on_the_button() -> Point<Pixels> {
    point(px(430.), px(310.))
}

fn open<'a>(
    cx: &'a mut TestAppContext,
    skin: Skin,
    text: &'static str,
) -> &'a mut VisualTestContext {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let (_, cx) = cx.add_window_view(move |_, _| Harness { text });
    cx.simulate_resize(size(px(1000.), px(700.)));
    draw(cx);
    cx
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn wait(cx: &mut VisualTestContext, milliseconds: u64) {
    cx.executor()
        .advance_clock(Duration::from_millis(milliseconds));
    cx.run_until_parked();
    draw(cx);
}

/// The text of the shown tooltip.
fn shown(cx: &mut VisualTestContext) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(TOOLTIP_SELECTOR)
}

fn hover(cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(on_the_button(), None, Modifiers::default());
    wait(cx, 500);
}

#[gpui::test]
fn a_tooltip_shows_after_a_rest_and_a_press_hides_it(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Adwaita, "Add");
    cx.simulate_mouse_move(on_the_button(), None, Modifiers::default());
    wait(cx, 499);
    assert_eq!(shown(cx), None);
    wait(cx, 1);
    assert!(shown(cx).is_some());

    cx.simulate_mouse_down(on_the_button(), MouseButton::Left, Modifiers::default());
    draw(cx);
    assert_eq!(shown(cx), None);
}

#[gpui::test]
fn gnome_puts_it_below_the_button(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Adwaita, "Add");
    hover(cx);
    let text = shown(cx).unwrap();
    // 34 px of button, the gap of 4, the border and the padding.
    assert!((text.top() - px(345.)).abs() <= px(1.), "{text:?}");
    assert!((text.center().x - px(450.)).abs() <= px(1.), "{text:?}");
}

#[gpui::test]
fn windows_puts_it_above_the_pointer(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Windows, "Add");
    hover(cx);
    let text = shown(cx).unwrap();
    assert!(text.bottom() < on_the_button().y - px(12.), "{text:?}");
    assert!(
        (text.center().x - on_the_button().x).abs() <= px(1.),
        "{text:?}"
    );
}

#[gpui::test]
fn macos_puts_it_below_the_pointer(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Mac, "Add");
    hover(cx);
    let text = shown(cx).unwrap();
    assert!(text.top() > on_the_button().y + px(20.), "{text:?}");
    // The border and the padding.
    assert!(
        (text.left() - on_the_button().x - px(8.)).abs() <= px(1.),
        "{text:?}"
    );
}

#[gpui::test]
fn it_is_in_the_font_around_the_button(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Adwaita, "Add");
    hover(cx);
    assert!(cx.debug_bounds("native-skin-tooltip-in-Around").is_some());
}

#[gpui::test]
fn gnome_wraps_a_long_text_after_50_characters(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Adwaita, LONG);
    hover(cx);
    let text = shown(cx).unwrap();
    // 50 characters of half of 14.67 px.
    assert!(text.size.width <= px(367.), "{text:?}");
    assert!(text.size.height > px(30.), "{text:?}");
}

#[gpui::test]
fn macos_wraps_a_long_text(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Mac, LONG);
    hover(cx);
    let text = shown(cx).unwrap();
    // 300 px less the padding and the border.
    assert!(text.size.width <= px(284.), "{text:?}");
    assert!(text.size.height > px(20.), "{text:?}");
}

#[gpui::test]
fn windows_wraps_a_long_text(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Windows, LONG);
    hover(cx);
    let text = shown(cx).unwrap();
    assert!(text.size.width <= px(300.), "{text:?}");
    // More than one line of 12 px text.
    assert!(text.size.height > px(24.), "{text:?}");
}
