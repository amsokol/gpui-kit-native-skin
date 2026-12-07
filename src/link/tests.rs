//! The link in a window: where it leads, and what it takes from the application.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, InteractiveElement as _, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    ParentElement as _, Render, StatefulInteractiveElement as _, Styled as _, TestAppContext,
    VisualTestContext, Window, div, point, px,
};

use super::Link;
use crate::Skin;
use crate::draw::FOCUS_RING_SELECTOR;

/// What happened, in order.
type Log = Rc<RefCell<Vec<String>>>;

#[derive(Clone, Copy)]
struct Setup {
    skin: Skin,
    disabled: bool,
    /// The application opens the target itself.
    inside: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            skin: Skin::Windows,
            disabled: false,
            inside: false,
        }
    }
}

struct Harness {
    setup: Setup,
    log: Log,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let Setup {
            skin,
            disabled,
            inside,
        } = self.setup;
        let clicked = self.log.clone();
        let opened = self.log.clone();
        let around = self.log.clone();
        let mut link = Link::new("link")
            .href("https://example.com")
            .skin(skin)
            .disabled(disabled)
            .tooltip("Example")
            .w(px(100.))
            .child(
                div()
                    .debug_selector(|| "link-text".to_owned())
                    .w(px(40.))
                    .h(px(10.)),
            )
            .on_click(move |_, _, _| clicked.borrow_mut().push("click".to_owned()));
        if inside {
            link = link
                .open_with(move |href, _, _, _| opened.borrow_mut().push(format!("open {href}")));
        }
        div()
            .id("around")
            .size(px(200.))
            .flex()
            .items_start()
            .on_click(move |_, _, _| around.borrow_mut().push("around".to_owned()))
            .child(link)
    }
}

fn open(cx: &mut TestAppContext, setup: Setup) -> (&mut VisualTestContext, Log) {
    cx.update(gpui::init);
    let log = Log::default();
    let harness_log = log.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        setup,
        log: harness_log,
    });
    draw(cx);
    (cx, log)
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

fn click(cx: &mut VisualTestContext) {
    cx.simulate_click(point(px(20.), px(10.)), Modifiers::default());
}

#[gpui::test]
fn a_click_opens_the_target_and_tells_the_application(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, Setup::default());
    click(cx);
    assert_eq!(cx.opened_url().as_deref(), Some("https://example.com"));
    assert_eq!(log.borrow().first().map(String::as_str), Some("click"));
}

#[gpui::test]
fn an_application_may_open_the_target_itself(cx: &mut TestAppContext) {
    let setup = Setup {
        inside: true,
        ..Setup::default()
    };
    let (cx, log) = open(cx, setup);
    click(cx);
    assert_eq!(cx.opened_url(), None);
    assert_eq!(
        log.borrow().get(..2),
        Some(["open https://example.com".to_owned(), "click".to_owned()].as_slice())
    );
}

#[gpui::test]
fn enter_and_space_follow_it(cx: &mut TestAppContext) {
    let (cx, log) = open(cx, Setup::default());
    tab(cx);
    press(cx, "enter");
    press(cx, "space");
    let clicks = log
        .borrow()
        .iter()
        .filter(|entry| *entry == "click")
        .count();
    assert_eq!(clicks, 2);
    assert!(cx.opened_url().is_some());
}

#[gpui::test]
fn the_ring_is_for_the_keyboard_alone(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Setup::default());
    click(cx);
    draw(cx);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none());
    tab(cx);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some());
}

#[gpui::test]
fn a_disabled_link_does_nothing(cx: &mut TestAppContext) {
    let setup = Setup {
        disabled: true,
        ..Setup::default()
    };
    let (cx, log) = open(cx, setup);
    click(cx);
    tab(cx);
    press(cx, "enter");
    press(cx, "space");
    assert_eq!(cx.opened_url(), None);
    // Neither does the click reach what is around the link.
    assert!(log.borrow().is_empty());
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none());
}

fn shape(cx: &mut TestAppContext, skin: Skin) -> [f32; 3] {
    let setup = Setup {
        skin,
        ..Setup::default()
    };
    let (cx, _) = open(cx, setup);
    let link = cx.debug_bounds("native-skin-link").unwrap();
    let text = cx.debug_bounds("link-text").unwrap();
    [
        link.size.width.into(),
        link.size.height.into(),
        (text.origin.x - link.origin.x).into(),
    ]
}

/// The width is the application's; the height and the padding are the skin's.
#[gpui::test]
fn each_skin_has_its_own_shape(cx: &mut TestAppContext) {
    assert_eq!(shape(cx, Skin::Mac), [100., 16., 0.]);
    assert_eq!(shape(cx, Skin::Windows), [100., 32., 12.]);
    assert_eq!(shape(cx, Skin::Adwaita), [100., 34., 17.]);
}
