//! Tooltips in a window: of a button and of the application's own elements, when they
//! show and where.

use std::time::Duration;

use gpui::component::ActiveTheme as _;
use gpui::{
    Bounds, Context, InteractiveElement as _, IntoElement, Modifiers, MouseButton,
    ParentElement as _, Pixels, Point, Render, Stateful, StatefulInteractiveElement as _,
    Styled as _, TestAppContext, VisualTestContext, Window, div, point, px, size,
};

use super::{TOOLTIP_SELECTOR, Tooltip, TooltipExt as _};
use crate::{Button, Skin, set_skin};

const LONG: &str = "A tooltip that says far more than a tooltip should, so that it cannot \
                    fit on one line of the widest tooltip of any system";

struct Harness {
    text: &'static str,
}

/// An element of the application's own, `width` by `height` at `left` and `top`.
fn area(id: &'static str, left: f32, top: f32, width: f32, height: f32) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .absolute()
        .left(px(left))
        .top(px(top))
        .w(px(width))
        .h(px(height))
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Everything is far from every edge, so that no tooltip has to flip.
        div()
            .size_full()
            .font_family("Around")
            .child(
                div().absolute().left(px(400.)).top(px(300.)).child(
                    Button::new("button")
                        .label("A button")
                        .tooltip(self.text)
                        .w(px(100.)),
                ),
            )
            .child(area("low", 700., 300., 100., 40.).native_tooltip(self.text))
            .child(area("high", 100., 100., 100., 100.).native_tooltip(self.text))
            .child(area("wide", 300., 500., 400., 30.).native_tooltip(self.text))
            .child(
                area("built", 100., 300., 100., 30.)
                    .tooltip(|window, cx| Tooltip::new("Built").build(window, cx)),
            )
            .child(
                area("skinned", 600., 100., 100., 30.)
                    .native_tooltip(Tooltip::new(self.text).skin(Skin::Windows)),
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

fn hover_at(cx: &mut VisualTestContext, place: Point<Pixels>) {
    cx.simulate_mouse_move(place, None, Modifiers::default());
    wait(cx, 500);
}

fn hover(cx: &mut VisualTestContext) {
    hover_at(cx, on_the_button());
}

/// The text of a GNOME tooltip has its middle at `x` and, inside the border and the
/// padding, its top at `top`.
fn assert_below(cx: &mut VisualTestContext, x: f32, top: f32) {
    let text = shown(cx).unwrap();
    assert!(
        (text.center().x - px(x)).abs() <= px(1.),
        "{text:?}, not {x}"
    );
    assert!(
        (text.top() - px(top + 7.)).abs() <= px(1.),
        "{text:?}, not {top}"
    );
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

#[gpui::test]
fn gnome_puts_it_below_an_element_of_the_applications(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Adwaita, "Add");
    hover_at(cx, point(px(730.), px(310.)));
    // 4 px below the element, centered on it.
    assert_below(cx, 750., 344.);
}

#[gpui::test]
fn gnome_puts_it_by_the_pointer_on_a_high_element(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Adwaita, "Add");
    hover_at(cx, point(px(130.), px(150.)));
    // Below the 24 px of the pointer, which start 4 px before its place.
    assert_below(cx, 138., 170.);
}

#[gpui::test]
fn gnome_keeps_it_by_the_pointer_on_a_wide_element(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Adwaita, "Add");
    hover_at(cx, point(px(320.), px(515.)));
    // 32 px from the pointer, not at the element's middle, 500.
    assert_below(cx, 352., 534.);
}

#[gpui::test]
fn a_built_tooltip_goes_by_the_pointer_in_the_themes_font(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Adwaita, "Add");
    hover_at(cx, point(px(130.), px(315.)));
    assert_below(cx, 138., 335.);
    let font = cx.update(|_, cx| cx.theme().font_family.clone());
    let selector: &'static str = format!("{TOOLTIP_SELECTOR}-in-{font}").leak();
    assert!(cx.debug_bounds(selector).is_some(), "{selector}");
}

#[gpui::test]
fn a_tooltip_without_a_skin_takes_the_one_set_for_all(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Windows, "Add");
    let place = point(px(710.), px(310.));
    hover_at(cx, place);
    assert!(shown(cx).unwrap().bottom() < place.y - px(12.));
}

#[gpui::test]
fn a_tooltip_with_a_skin_of_its_own_keeps_it(cx: &mut TestAppContext) {
    let cx = open(cx, Skin::Adwaita, "Add");
    let place = point(px(650.), px(115.));
    hover_at(cx, place);
    // Above the pointer, as on Windows.
    assert!(shown(cx).unwrap().bottom() < place.y - px(12.));
}
