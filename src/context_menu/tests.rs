//! A menu over an area of a window: how each system opens it, and what is inside.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::base::input::InputState;
use gpui::{
    AppContext as _, Context, Entity, IntoElement, Modifiers, MouseButton, MouseDownEvent,
    MouseUpEvent, ParentElement as _, Pixels, Point, Render, Styled as _, TestAppContext,
    VisualTestContext, Window, div, point, px,
};

use super::{AREA_SELECTOR, ContextMenu};
use crate::input::{FIELD_SELECTOR, Input};
use crate::menu::items::{PopupMenu, PopupMenuItem};
use crate::menu::rows::{COMMAND_SELECTOR, MENU_SELECTOR};
use crate::{Button, Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

type Heard = Rc<RefCell<Vec<&'static str>>>;

struct Harness {
    state: Entity<InputState>,
    heard: Heard,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let paste = self.heard.clone();
        let button = self.heard.clone();
        div().size(px(600.)).pt(px(20.)).pl(px(50.)).child(
            ContextMenu::new("area")
                .w(px(300.))
                .h(px(200.))
                .menu(
                    PopupMenu::new().item(
                        PopupMenuItem::new("Paste")
                            .on_click(move |_, _| paste.borrow_mut().push("paste")),
                    ),
                )
                .child(Input::new(&self.state).w(px(200.)))
                .child(
                    Button::new("inside")
                        .label("Inside")
                        .on_click(move |_, _, _| button.borrow_mut().push("button")),
                ),
        )
    }
}

fn open(cx: &mut TestAppContext, skin: Skin) -> (&mut VisualTestContext, Heard) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let heard = Heard::default();
    let harness_heard = heard.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| Harness {
        state: cx.new(|cx| InputState::new(window, cx).default_value("Ada")),
        heard: harness_heard,
    });
    cx.update(|window, _| window.activate_window());
    draw(cx);
    (cx, heard)
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

/// An empty part of the area.
fn empty(cx: &mut VisualTestContext) -> Point<Pixels> {
    let area = cx.debug_bounds(AREA_SELECTOR).unwrap();
    point(area.left() + px(250.), area.bottom() - px(30.))
}

fn right_click(cx: &mut VisualTestContext, at: Point<Pixels>) {
    cx.simulate_mouse_down(at, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(at, MouseButton::Right, Modifiers::default());
    draw(cx);
}

fn control_click(cx: &mut VisualTestContext, at: Point<Pixels>) {
    let held = Modifiers {
        control: true,
        ..Modifiers::default()
    };
    cx.simulate_event(MouseDownEvent {
        position: at,
        modifiers: held,
        button: MouseButton::Left,
        click_count: 1,
        first_mouse: false,
    });
    cx.simulate_event(MouseUpEvent {
        position: at,
        modifiers: held,
        button: MouseButton::Left,
        click_count: 1,
    });
    draw(cx);
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(MENU_SELECTOR).is_some()
}

fn rows(cx: &mut VisualTestContext) -> usize {
    (0..8)
        .filter(|index| {
            let selector = format!("{COMMAND_SELECTOR}-{index}");
            cx.debug_bounds(Box::leak(selector.into_boxed_str()))
                .is_some()
        })
        .count()
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    draw(cx);
}

#[gpui::test]
fn a_right_click_opens_the_menu_at_the_pointer(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, heard) = open(cx, skin);
        let at = empty(cx);
        right_click(cx, at);
        assert!(is_open(cx), "{skin:?}");
        let menu = cx.debug_bounds(MENU_SELECTOR).unwrap();
        if skin == Skin::Adwaita {
            assert_eq!(menu.top(), at.y + px(12.), "{skin:?}");
            assert!((menu.center().x - at.x).abs() <= px(1.), "{skin:?}");
        } else {
            assert_eq!(menu.origin, at, "{skin:?}");
        }
        press(cx, "down enter");
        assert!(!is_open(cx), "{skin:?}");
        assert_eq!(*heard.borrow(), ["paste"], "{skin:?}");
    }
}

#[gpui::test]
fn a_press_alone_opens_nothing(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Windows);
    let at = empty(cx);
    cx.simulate_click(at, Modifiers::default());
    draw(cx);
    assert!(!is_open(cx));
}

#[gpui::test]
fn a_second_right_click_moves_the_menu(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Mac);
    let at = empty(cx);
    right_click(cx, at);
    let moved = point(at.x - px(150.), at.y);
    right_click(cx, moved);
    assert_eq!(cx.debug_bounds(MENU_SELECTOR).unwrap().origin, moved);
}

#[gpui::test]
fn a_field_inside_keeps_its_own_menu(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, _) = open(cx, skin);
        let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
        right_click(cx, point(field.left() + px(14.), field.center().y));
        // The field's menu of five or six lines, not the area's of one.
        assert!(rows(cx) > 1, "{skin:?}");
    }
}

#[gpui::test]
fn shift_f10_and_the_menu_key_open_it_but_not_on_the_mac(cx: &mut TestAppContext) {
    for skin in SKINS {
        for key in ["shift-f10", "menu"] {
            let (cx, heard) = open(cx, skin);
            // Into the area: a press on its empty part gives it the focus.
            let at = empty(cx);
            cx.simulate_click(at, Modifiers::default());
            draw(cx);
            press(cx, key);
            assert_eq!(is_open(cx), skin != Skin::Mac, "{skin:?} {key}");
            if skin != Skin::Mac {
                // Opened by a key, the first command is highlighted.
                press(cx, "enter");
                assert_eq!(*heard.borrow(), ["paste"], "{skin:?} {key}");
            }
        }
    }
}

#[gpui::test]
fn control_and_a_click_open_it_on_the_mac_alone(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, heard) = open(cx, skin);
        let at = empty(cx);
        control_click(cx, at);
        assert_eq!(is_open(cx), skin == Skin::Mac, "{skin:?}");
        assert!(heard.borrow().is_empty(), "{skin:?}");
    }
}

/// Asked for again while open, the menu still knows where its commands go.
#[gpui::test]
fn opening_it_again_keeps_the_focus_it_gives_back(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, heard) = open(cx, skin);
        let at = empty(cx);
        cx.simulate_click(at, Modifiers::default());
        draw(cx);
        let before = cx.update(|window, cx| window.focused(cx));
        for at in [at, point(at.x - px(150.), at.y)] {
            if skin == Skin::Mac {
                control_click(cx, at);
            } else {
                press(cx, "shift-f10");
            }
            assert!(is_open(cx), "{skin:?}");
        }
        press(cx, "down enter");
        assert!(!is_open(cx), "{skin:?}");
        assert_eq!(*heard.borrow(), ["paste"], "{skin:?}");
        let after = cx.update(|window, cx| window.focused(cx));
        assert_eq!(after, before, "{skin:?}");
    }
}

#[gpui::test]
fn an_area_without_a_menu_opens_nothing(cx: &mut TestAppContext) {
    struct Empty;
    impl Render for Empty {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ContextMenu::new("empty").size(px(100.))
        }
    }
    cx.update(gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Empty);
    draw(cx);
    right_click(cx, point(px(10.), px(10.)));
    assert!(!is_open(cx));
}
