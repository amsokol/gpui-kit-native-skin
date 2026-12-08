//! A group in a window: its sizes, and what a press on a row and in it does.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::base::LayoutDirection;
use gpui::component::IconName;
use gpui::{
    Bounds, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    ParentElement as _, Pixels, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    div, px, rgb, size,
};

use super::look::group_look;
use super::{
    CHEVRON_SELECTOR, GroupBox, GroupRow, HEADER_SELECTOR, ITEM_SELECTOR, SEPARATOR_SELECTOR,
    corners,
};
use crate::look::Palette;
use crate::{Button, Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

/// What was pressed: `opened` by the rows, `inside` by the buttons in them.
#[derive(Default)]
struct Heard {
    opened: Vec<&'static str>,
    inside: usize,
}

/// Five items: a row with a button, one that opens and has a button, one that opens but
/// is disabled, a title alone, and content that is not a row.
struct Harness {
    heard: Rc<RefCell<Heard>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let opens = |name| {
            let heard = self.heard.clone();
            move |_: &gpui::ClickEvent, _: &mut Window, _: &mut gpui::App| {
                heard.borrow_mut().opened.push(name);
            }
        };
        let heard = self.heard.clone();
        let inside = Button::new("inside")
            .label("Edit")
            .on_click(move |_, _, _| heard.borrow_mut().inside += 1);
        div().w(px(400.)).child(
            GroupBox::new("group")
                .title("Network")
                .row(
                    GroupRow::new("plain", "Wi-Fi")
                        .description("Home")
                        .child(Button::new("other").label("Join")),
                )
                .row(
                    GroupRow::new("proxy", "Proxy")
                        .icon(IconName::Globe)
                        .on_click(opens("proxy"))
                        .child(inside),
                )
                .row(
                    GroupRow::new("vpn", "VPN")
                        .disabled(true)
                        .on_click(opens("vpn")),
                )
                .row(GroupRow::new("alone", "Firewall"))
                .child(div().h(px(20.))),
        )
    }
}

fn draw(cx: &mut VisualTestContext) {
    // Twice, so that what the first frame learns is in the second.
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn open(
    cx: &mut TestAppContext,
    skin: Skin,
    direction: LayoutDirection,
) -> (&mut VisualTestContext, Rc<RefCell<Heard>>) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
        direction.set_global(cx);
    });
    let heard = Rc::new(RefCell::new(Heard::default()));
    let kept = heard.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness { heard: kept });
    cx.simulate_resize(size(px(600.), px(600.)));
    draw(cx);
    (cx, heard)
}

fn find(cx: &mut VisualTestContext, name: &str, index: usize) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(Box::leak(format!("{name}-{index}").into_boxed_str()))
}

fn bounds(cx: &mut VisualTestContext, name: &str, index: usize) -> Bounds<Pixels> {
    find(cx, name, index).unwrap()
}

/// Clicks a row near its start, where it has no control.
fn click_row(cx: &mut VisualTestContext, index: usize) {
    let row = bounds(cx, ITEM_SELECTOR, index);
    cx.simulate_click(
        gpui::point(row.left() + px(60.), row.center().y),
        Modifiers::default(),
    );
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

/// Moves the focus as Tab does.
fn tab(cx: &mut VisualTestContext) {
    cx.update(Window::focus_next);
    draw(cx);
}

#[gpui::test]
fn a_row_is_as_high_as_its_system_makes_it(cx: &mut TestAppContext) {
    // A title alone, and one with a description and a button.
    for (skin, alone, full) in [
        (Skin::Mac, 40., 56.),
        (Skin::Windows, 68., 70.),
        (Skin::Adwaita, 54., 56.),
    ] {
        let (cx, _) = open(cx, skin, LayoutDirection::Ltr);
        assert_eq!(
            bounds(cx, ITEM_SELECTOR, 3).size.height,
            px(alone),
            "{skin:?}"
        );
        assert_eq!(
            bounds(cx, ITEM_SELECTOR, 0).size.height,
            px(full),
            "{skin:?}"
        );
        assert_eq!(
            bounds(cx, ITEM_SELECTOR, 0).size.width,
            px(400.),
            "{skin:?}"
        );
    }
}

#[gpui::test]
fn the_items_of_a_box_have_lines_between_them(cx: &mut TestAppContext) {
    for skin in [Skin::Mac, Skin::Adwaita] {
        let (cx, _) = open(cx, skin, LayoutDirection::Ltr);
        assert!(find(cx, SEPARATOR_SELECTOR, 0).is_none(), "{skin:?}");
        for index in 1..5 {
            let line = bounds(cx, SEPARATOR_SELECTOR, index);
            assert_eq!(line.top(), bounds(cx, ITEM_SELECTOR, index - 1).bottom());
            assert_eq!(line.bottom(), bounds(cx, ITEM_SELECTOR, index).top());
        }
        assert!(find(cx, SEPARATOR_SELECTOR, 5).is_none(), "{skin:?}");
        assert!(cx.debug_bounds(HEADER_SELECTOR).is_some(), "{skin:?}");
    }
}

#[gpui::test]
fn the_cards_of_windows_are_apart(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Windows, LayoutDirection::Ltr);
    for index in 1..5 {
        assert!(find(cx, SEPARATOR_SELECTOR, index).is_none());
        let gap =
            bounds(cx, ITEM_SELECTOR, index).top() - bounds(cx, ITEM_SELECTOR, index - 1).bottom();
        assert_eq!(gap, px(4.), "{index}");
    }
}

#[gpui::test]
fn only_a_row_that_opens_has_a_chevron(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, _) = open(cx, skin, LayoutDirection::Ltr);
        let chevrons = (0..5)
            .map(|index| find(cx, CHEVRON_SELECTOR, index).is_some())
            .collect::<Vec<_>>();
        assert_eq!(chevrons, [false, true, true, false, false], "{skin:?}");
        let row = bounds(cx, ITEM_SELECTOR, 1);
        assert!(bounds(cx, CHEVRON_SELECTOR, 1).left() > row.center().x);
    }
}

#[gpui::test]
fn right_to_left_the_chevron_is_on_the_left(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Adwaita, LayoutDirection::Rtl);
    let row = bounds(cx, ITEM_SELECTOR, 1);
    assert!(bounds(cx, CHEVRON_SELECTOR, 1).right() < row.center().x);
}

#[gpui::test]
fn a_press_opens_a_row_that_opens(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, heard) = open(cx, skin, LayoutDirection::Ltr);
        for index in 0..5 {
            click_row(cx, index);
        }
        assert_eq!(heard.borrow().opened, ["proxy"], "{skin:?}");
        assert_eq!(heard.borrow().inside, 0, "{skin:?}");
    }
}

#[gpui::test]
fn a_press_on_a_control_in_a_row_leaves_the_row_alone(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, heard) = open(cx, skin, LayoutDirection::Ltr);
        // The button ends where the chevron's margin begins.
        let chevron = bounds(cx, CHEVRON_SELECTOR, 1);
        cx.simulate_click(
            gpui::point(chevron.left() - px(30.), chevron.center().y),
            Modifiers::default(),
        );
        draw(cx);
        assert_eq!(heard.borrow().inside, 1, "{skin:?}");
        assert!(heard.borrow().opened.is_empty(), "{skin:?}");
    }
}

#[gpui::test]
fn the_keyboard_opens_a_row_or_presses_its_control(cx: &mut TestAppContext) {
    for key in ["enter", "space"] {
        let (cx, heard) = open(cx, Skin::Mac, LayoutDirection::Ltr);
        // The button of the first row, then the second row, then its button.
        tab(cx);
        tab(cx);
        press(cx, key);
        assert_eq!(heard.borrow().opened, ["proxy"], "{key}");
        assert_eq!(heard.borrow().inside, 0, "{key}");
        tab(cx);
        press(cx, key);
        assert_eq!(heard.borrow().opened, ["proxy"], "{key}");
        assert_eq!(heard.borrow().inside, 1, "{key}");
        // The disabled row is passed by.
        tab(cx);
        press(cx, key);
        assert!(!heard.borrow().opened.contains(&"vpn"), "{key}");
    }
}

#[test]
fn only_the_ends_of_a_box_are_rounded() {
    let palette = Palette {
        dark: false,
        accent: rgb(0x0035_84e4).into(),
        accent_foreground: gpui::white(),
        background: gpui::white(),
    };
    let places = |skin| {
        let look = group_look(skin, palette);
        [0, 1, 2].map(|index| corners(&look, index, 3))
    };
    assert_eq!(places(Skin::Mac), [(12., 0.), (0., 0.), (0., 12.)]);
    assert_eq!(places(Skin::Adwaita), [(12., 0.), (0., 0.), (0., 12.)]);
    assert_eq!(places(Skin::Windows), [(4., 4.); 3]);
    let look = group_look(Skin::Mac, palette);
    assert_eq!(corners(&look, 0, 1), (12., 12.));
}
