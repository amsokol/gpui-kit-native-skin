//! The collapsible in a window: opening and closing it, and what it hides.

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::{
    Context, InteractiveElement as _, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point,
    px,
};

use super::Collapsible;
use crate::draw::FOCUS_RING_SELECTOR;
use crate::{Button, Skin};

const HEADER: &str = "native-skin-collapsible-header";
const CONTENT: &str = "native-skin-collapsible-content";

/// What happened, in order.
type Log = Rc<RefCell<Vec<String>>>;

struct Harness {
    skin: Skin,
    open: bool,
    disabled: bool,
    log: Log,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inside = self.log.clone();
        let log = self.log.clone();
        let view = cx.entity();
        div().w(px(300.)).h(px(400.)).child(
            Collapsible::new("more")
                .title("More")
                .skin(self.skin)
                .open(self.open)
                .disabled(self.disabled)
                .content(
                    div().debug_selector(|| "inside".to_owned()).child(
                        Button::new("inside")
                            .label("Inside")
                            .on_click(move |_, _, _| inside.borrow_mut().push("inside".to_owned())),
                    ),
                )
                .on_change(move |open, _, cx| {
                    log.borrow_mut().push(format!("open {open}"));
                    let open = *open;
                    view.update(cx, |view, cx| {
                        view.open = open;
                        cx.notify();
                    });
                }),
        )
    }
}

fn open_window(
    cx: &mut TestAppContext,
    skin: Skin,
    open: bool,
    disabled: bool,
) -> (&mut VisualTestContext, Log) {
    cx.update(gpui::init);
    let log = Log::default();
    let harness_log = log.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        skin,
        open,
        disabled,
        log: harness_log,
    });
    draw(cx);
    (cx, log)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

/// Lets an opening or a closing finish.
fn settle(cx: &mut VisualTestContext) {
    draw(cx);
    cx.executor().advance_clock(Duration::from_secs(1));
    draw(cx);
    draw(cx);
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

fn click_header(cx: &mut VisualTestContext) {
    let header = cx.debug_bounds(HEADER).unwrap();
    cx.simulate_click(
        header.origin + point(px(10.), px(10.)),
        Modifiers::default(),
    );
}

#[gpui::test]
fn a_click_opens_it_and_another_closes_it(cx: &mut TestAppContext) {
    let (cx, log) = open_window(cx, Skin::Windows, false, false);
    assert!(cx.debug_bounds(CONTENT).is_none());

    click_header(cx);
    settle(cx);
    assert!(cx.debug_bounds(CONTENT).is_some());

    click_header(cx);
    settle(cx);
    assert!(cx.debug_bounds(CONTENT).is_none());
    assert_eq!(*log.borrow(), ["open true", "open false"]);
}

#[gpui::test]
fn enter_and_space_open_and_close_it(cx: &mut TestAppContext) {
    let (cx, log) = open_window(cx, Skin::Adwaita, false, false);
    tab(cx);
    press(cx, "enter");
    settle(cx);
    press(cx, "space");
    settle(cx);
    assert_eq!(*log.borrow(), ["open true", "open false"]);
}

/// A closed section keeps nothing for the keyboard to find.
#[gpui::test]
fn the_keyboard_does_not_reach_hidden_content(cx: &mut TestAppContext) {
    let (cx, log) = open_window(cx, Skin::Mac, false, false);
    assert!(cx.debug_bounds("inside").is_none());
    // The header is all there is, so Tab comes back to it.
    tab(cx);
    tab(cx);
    press(cx, "enter");
    assert_eq!(*log.borrow(), ["open true"]);
}

#[gpui::test]
fn the_keyboard_reaches_what_is_open(cx: &mut TestAppContext) {
    let (cx, log) = open_window(cx, Skin::Mac, true, false);
    tab(cx);
    tab(cx);
    press(cx, "enter");
    assert_eq!(*log.borrow(), ["inside"]);
}

#[gpui::test]
fn the_ring_is_for_the_keyboard_alone(cx: &mut TestAppContext) {
    let (cx, _) = open_window(cx, Skin::Windows, false, false);
    click_header(cx);
    settle(cx);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none());
    tab(cx);
    tab(cx);
    // The header again, after the button inside.
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some());
}

#[gpui::test]
fn a_disabled_header_does_nothing(cx: &mut TestAppContext) {
    let (cx, log) = open_window(cx, Skin::Windows, false, true);
    click_header(cx);
    tab(cx);
    press(cx, "enter");
    press(cx, "space");
    assert!(log.borrow().is_empty());
    assert!(cx.debug_bounds(CONTENT).is_none());
}

/// Height and width of the header, and where the content begins under its top.
fn shape(cx: &mut TestAppContext, skin: Skin) -> (f32, bool, f32) {
    let (cx, _) = open_window(cx, skin, true, false);
    settle(cx);
    let header = cx.debug_bounds(HEADER).unwrap();
    let content = cx.debug_bounds(CONTENT).unwrap();
    (
        header.size.height.into(),
        header.size.width == px(300.),
        (content.origin.y - header.origin.y).into(),
    )
}

#[gpui::test]
fn each_skin_has_its_own_shape(cx: &mut TestAppContext) {
    assert_eq!(shape(cx, Skin::Mac), (20., false, 20.));
    assert_eq!(shape(cx, Skin::Windows), (48., true, 48.));
    assert_eq!(shape(cx, Skin::Adwaita), (54., true, 54.));
}
