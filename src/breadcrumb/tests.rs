//! The breadcrumb in a window: following its links with the pointer and the keyboard.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, ParentElement as _,
    Render, Styled as _, TestAppContext, VisualTestContext, Window, div, px,
};

use super::{Breadcrumb, BreadcrumbItem, ROOT_SELECTOR};
use crate::draw::FOCUS_RING_SELECTOR;
use crate::{Button, Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

/// Two links, a disabled item with a handler, and the current page with one.
struct Harness {
    clicks: Rc<RefCell<Vec<usize>>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let item = |index: usize, label: &'static str| {
            let clicks = self.clicks.clone();
            BreadcrumbItem::new(label).on_click(move |_, _, _| clicks.borrow_mut().push(index))
        };
        div()
            .size(px(600.))
            .p(px(20.))
            .flex()
            .flex_col()
            .items_start()
            .child(
                Breadcrumb::new()
                    .child(item(0, "Home"))
                    .child(item(1, "Documents"))
                    .child(item(2, "Archive").disabled(true))
                    .child(item(3, "Reports")),
            )
    }
}

fn open_window(
    cx: &mut TestAppContext,
    skin: Skin,
) -> (&mut VisualTestContext, Rc<RefCell<Vec<usize>>>) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let harness_clicks = clicks.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        clicks: harness_clicks,
    });
    draw(cx);
    (cx, clicks)
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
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

#[gpui::test]
fn only_the_links_answer_the_pointer(cx: &mut TestAppContext) {
    let (cx, clicks) = open_window(cx, Skin::Windows);
    for selector in [
        "native-skin-breadcrumb-item-1",
        "native-skin-breadcrumb-item-2",
        "native-skin-breadcrumb-item-3",
        "native-skin-breadcrumb-item-0",
    ] {
        click(cx, selector);
    }
    assert_eq!(*clicks.borrow(), [1, 0]);
}

#[gpui::test]
fn the_keyboard_goes_from_link_to_link(cx: &mut TestAppContext) {
    let (cx, clicks) = open_window(cx, Skin::Adwaita);
    tab(cx);
    press(cx, "enter");
    tab(cx);
    press(cx, "space");
    // Past the disabled item and the current one, round to the first.
    tab(cx);
    press(cx, "enter");
    assert_eq!(*clicks.borrow(), [0, 1, 0]);
}

#[gpui::test]
fn the_ring_shows_for_the_keyboard_alone(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, _) = open_window(cx, skin);
        tab(cx);
        press(cx, "enter");
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some(), "{skin:?}");
        click(cx, "native-skin-breadcrumb-item-0");
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(), "{skin:?}");
    }
}

#[gpui::test]
fn the_items_follow_each_other_at_each_skins_height(cx: &mut TestAppContext) {
    let (cx, _) = open_window(cx, Skin::Mac);
    for (skin, height) in SKINS.into_iter().zip([20., 26., 34.]) {
        cx.update(|_, cx| set_skin(cx, skin));
        draw(cx);
        let root = cx.debug_bounds(ROOT_SELECTOR).unwrap();
        assert_eq!(root.size.height, px(height), "{skin:?}");
        let first = cx.debug_bounds("native-skin-breadcrumb-item-0").unwrap();
        let second = cx.debug_bounds("native-skin-breadcrumb-item-1").unwrap();
        assert!(second.left() > first.right(), "{skin:?}");
    }
}

/// A path that a link cuts down to itself, between two buttons.
struct Folders {
    depth: usize,
    pressed: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for Folders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = |name: &'static str| {
            let pressed = self.pressed.clone();
            Button::new(name)
                .label(name)
                .on_click(move |_, _, _| pressed.borrow_mut().push(name))
        };
        let view = cx.entity();
        let folders = ["Home", "Documents"].into_iter().take(self.depth);
        div()
            .size(px(600.))
            .flex()
            .flex_col()
            .items_start()
            .child(button("before"))
            .child(
                Breadcrumb::new().children(folders.enumerate().map(|(index, folder)| {
                    let view = view.clone();
                    BreadcrumbItem::new(folder).on_click(move |_, _, cx| {
                        view.update(cx, |folders, cx| {
                            folders.depth = index + 1;
                            cx.notify();
                        });
                    })
                })),
            )
            .child(button("after"))
    }
}

#[gpui::test]
fn a_link_that_becomes_the_current_page_keeps_the_keyboards_place(cx: &mut TestAppContext) {
    for key in ["tab", "shift-tab"] {
        cx.update(gpui::init);
        let pressed = Rc::new(RefCell::new(Vec::new()));
        let folders_pressed = pressed.clone();
        let (view, cx) = cx.add_window_view(move |_, _| Folders {
            depth: 2,
            pressed: folders_pressed,
        });
        draw(cx);
        // Past the button before the path, to its first folder.
        tab(cx);
        tab(cx);
        press(cx, "enter");
        view.read_with(cx, |folders, _| assert_eq!(folders.depth, 1));
        if key == "tab" {
            tab(cx);
        } else {
            cx.update(Window::focus_prev);
            draw(cx);
        }
        press(cx, "enter");
        let next = if key == "tab" { "after" } else { "before" };
        assert_eq!(*pressed.borrow(), [next], "{key}");
    }
}
