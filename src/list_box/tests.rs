//! A list box in a window: its sizes, and choosing with the pointer and the keyboard.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::base::LayoutDirection;
use gpui::component::IconName;
use gpui::{
    Bounds, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    ParentElement as _, Pixels, Render, ScrollDelta, ScrollEvent, Styled as _, TestAppContext,
    VisualTestContext, Window, div, point, px,
};

use super::{ICON_SELECTOR, LIST_SELECTOR, ListBox, ListRow, PILL_SELECTOR, ROW_SELECTOR};
use crate::draw::FOCUS_RING_SELECTOR;
use crate::{Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

struct Harness {
    /// How many rows the list has.
    count: u8,
    /// Whether the second row has a description and an icon.
    full: bool,
    selected: Option<u8>,
    changes: Rc<RefCell<Vec<u8>>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let full = self.full;
        let rows = (0..self.count).map(move |value| {
            let row = ListRow::new(value, format!("Row {value}"));
            if full && value == 1 {
                row.description("More").icon(IconName::Globe)
            } else {
                row
            }
        });
        let mut list =
            ListBox::new("list")
                .rows(rows)
                .h(px(200.))
                .on_change(move |value, _, cx| {
                    view.update(cx, |harness, cx| {
                        harness.selected = Some(*value);
                        harness.changes.borrow_mut().push(*value);
                        cx.notify();
                    });
                });
        if let Some(selected) = self.selected {
            list = list.selected(selected);
        }
        div().w(px(300.)).child(list)
    }
}

type Changes = Rc<RefCell<Vec<u8>>>;

fn open(
    cx: &mut TestAppContext,
    skin: Skin,
    count: u8,
    full: bool,
    direction: LayoutDirection,
) -> (gpui::Entity<Harness>, &mut VisualTestContext, Changes) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
        direction.set_global(cx);
    });
    let changes = Changes::default();
    let kept = changes.clone();
    let (view, cx) = cx.add_window_view(move |_, _| Harness {
        count,
        full,
        selected: Some(0),
        changes: kept,
    });
    draw(cx);
    (view, cx, changes)
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn find(cx: &mut VisualTestContext, name: &str, index: usize) -> Option<Bounds<Pixels>> {
    cx.debug_bounds(Box::leak(format!("{name}-{index}").into_boxed_str()))
}

fn bounds(cx: &mut VisualTestContext, name: &str, index: usize) -> Bounds<Pixels> {
    find(cx, name, index).unwrap()
}

fn click(cx: &mut VisualTestContext, index: usize) {
    let row = bounds(cx, ROW_SELECTOR, index);
    cx.simulate_click(row.center(), Modifiers::default());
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

#[gpui::test]
fn the_rows_are_as_high_as_their_system_makes_them(cx: &mut TestAppContext) {
    // A title alone, then a row with a description among them: the height of each row,
    // and from the top of one to the top of the next.
    for (skin, one, two) in [
        (Skin::Mac, (24., 24.), (40., 40.)),
        (Skin::Windows, (36., 40.), (52., 56.)),
        (Skin::Adwaita, (54., 54.), (56., 56.)),
    ] {
        for (full, (height, step)) in [(false, one), (true, two)] {
            let (_, cx, _) = open(cx, skin, 3, full, LayoutDirection::Ltr);
            let rows = [0, 1, 2].map(|index| bounds(cx, ROW_SELECTOR, index));
            for row in rows {
                assert_eq!(row.size.height, px(height), "{skin:?} {full}");
            }
            assert_eq!(rows[1].top() - rows[0].top(), px(step), "{skin:?} {full}");
        }
    }
}

#[gpui::test]
fn the_list_is_as_high_as_it_is_told_and_scrolls(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (_, cx, _) = open(cx, skin, 30, false, LayoutDirection::Ltr);
        let list = cx.debug_bounds(LIST_SELECTOR).unwrap();
        assert_eq!(list.size.height, px(200.), "{skin:?}");
        assert_eq!(list.size.width, px(300.), "{skin:?}");
        assert!(find(cx, ROW_SELECTOR, 29).is_none(), "{skin:?}");
        cx.simulate_event(ScrollEvent {
            position: list.center(),
            delta: ScrollDelta::Pixels(point(px(0.), px(-4000.))),
            ..ScrollEvent::default()
        });
        draw(cx);
        let end = bounds(cx, ROW_SELECTOR, 29);
        assert!(end.bottom() <= list.bottom(), "{skin:?}");
    }
}

#[gpui::test]
fn a_click_chooses_a_row_once(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (_, cx, changes) = open(cx, skin, 3, true, LayoutDirection::Ltr);
        click(cx, 0);
        assert!(changes.borrow().is_empty(), "it is the chosen one already");
        click(cx, 2);
        click(cx, 2);
        assert_eq!(*changes.borrow(), [2], "{skin:?}");
    }
}

#[gpui::test]
fn the_arrows_choose_and_stop_at_the_ends(cx: &mut TestAppContext) {
    let (_, cx, changes) = open(cx, Skin::Mac, 3, false, LayoutDirection::Ltr);
    click(cx, 0);
    for key in ["up", "down", "down", "down", "up"] {
        press(cx, key);
    }
    assert_eq!(*changes.borrow(), [1, 2, 1]);
}

#[gpui::test]
fn the_arrows_bring_the_chosen_row_into_view(cx: &mut TestAppContext) {
    let (_, cx, changes) = open(cx, Skin::Adwaita, 30, false, LayoutDirection::Ltr);
    cx.update(Window::focus_next);
    draw(cx);
    for _ in 0..10 {
        press(cx, "down");
    }
    assert_eq!(changes.borrow().last(), Some(&10));
    let list = cx.debug_bounds(LIST_SELECTOR).unwrap();
    let row = bounds(cx, ROW_SELECTOR, 10);
    assert!(row.top() >= list.top() && row.bottom() <= list.bottom());
}

#[gpui::test]
fn the_applications_choice_is_shown_and_not_reported(cx: &mut TestAppContext) {
    let (view, cx, changes) = open(cx, Skin::Windows, 3, false, LayoutDirection::Ltr);
    assert!(find(cx, PILL_SELECTOR, 0).is_some());
    view.update(cx, |harness, cx| {
        harness.selected = Some(2);
        cx.notify();
    });
    draw(cx);
    assert!(find(cx, PILL_SELECTOR, 2).is_some());
    assert!(find(cx, PILL_SELECTOR, 0).is_none());
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn the_keyboard_draws_a_ring_where_the_system_does(cx: &mut TestAppContext) {
    for (skin, ringed) in [
        (Skin::Mac, false),
        (Skin::Windows, true),
        (Skin::Adwaita, true),
    ] {
        let (_, cx, _) = open(cx, skin, 3, false, LayoutDirection::Ltr);
        assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none(), "{skin:?}");
        cx.update(Window::focus_next);
        draw(cx);
        press(cx, "down");
        let ring = cx.debug_bounds(FOCUS_RING_SELECTOR);
        assert_eq!(ring.is_some(), ringed, "{skin:?}");
    }
}

#[gpui::test]
fn right_to_left_the_icon_and_the_pill_are_on_the_right(cx: &mut TestAppContext) {
    for (direction, on_the_right) in [(LayoutDirection::Ltr, false), (LayoutDirection::Rtl, true)] {
        let (view, cx, _) = open(cx, Skin::Windows, 3, true, direction);
        view.update(cx, |harness, cx| {
            harness.selected = Some(1);
            cx.notify();
        });
        draw(cx);
        let middle = bounds(cx, ROW_SELECTOR, 1).center().x;
        for part in [ICON_SELECTOR, PILL_SELECTOR] {
            let part = bounds(cx, part, 1);
            assert_eq!(part.left() > middle, on_the_right, "{direction:?}");
        }
    }
}

#[gpui::test]
fn with_nothing_chosen_down_takes_the_first_row_and_up_the_last(cx: &mut TestAppContext) {
    for (key, row) in [("down", 0), ("up", 29)] {
        let (view, cx, changes) = open(cx, Skin::Mac, 30, false, LayoutDirection::Ltr);
        view.update(cx, |harness, cx| {
            harness.selected = None;
            cx.notify();
        });
        draw(cx);
        cx.update(Window::focus_next);
        draw(cx);
        press(cx, key);
        assert_eq!(*changes.borrow(), [row], "{key}");
        let list = cx.debug_bounds(LIST_SELECTOR).unwrap();
        let chosen = bounds(cx, ROW_SELECTOR, usize::from(row));
        assert!(chosen.top() >= list.top() && chosen.bottom() <= list.bottom());
    }
}

#[gpui::test]
fn with_nothing_chosen_the_ring_is_on_the_first_row(cx: &mut TestAppContext) {
    for skin in [Skin::Windows, Skin::Adwaita] {
        let (view, cx, _) = open(cx, skin, 3, false, LayoutDirection::Ltr);
        view.update(cx, |harness, cx| {
            harness.selected = None;
            cx.notify();
        });
        draw(cx);
        cx.update(Window::focus_next);
        // A key that chooses nothing, so that the keyboard was the last input.
        press(cx, "shift");
        let ring = cx.debug_bounds(FOCUS_RING_SELECTOR).unwrap();
        assert!(
            ring.contains(&bounds(cx, ROW_SELECTOR, 0).center()),
            "{skin:?}"
        );
        press(cx, "up");
        let ring = cx.debug_bounds(FOCUS_RING_SELECTOR).unwrap();
        assert!(
            ring.contains(&bounds(cx, ROW_SELECTOR, 2).center()),
            "{skin:?}"
        );
    }
}

#[gpui::test]
fn with_nothing_chosen_the_mac_draws_no_ring(cx: &mut TestAppContext) {
    let (view, cx, _) = open(cx, Skin::Mac, 3, false, LayoutDirection::Ltr);
    view.update(cx, |harness, cx| {
        harness.selected = None;
        cx.notify();
    });
    draw(cx);
    cx.update(Window::focus_next);
    press(cx, "shift");
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_none());
}
