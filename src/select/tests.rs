//! The select in a window: opening, choosing and leaving it.

use std::{cell::RefCell, rc::Rc};

use gpui::base::Root;
use gpui::{
    AppContext as _, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    ParentElement as _, Render, Styled as _, TestAppContext, VisualTestContext, Window, div, point,
    px,
};

use super::{NO_RESULTS_SELECTOR, Select, TRIGGER_SELECTOR};
use crate::menu::list::OPTION_SELECTOR;
use crate::{Button, Skin, set_skin};

const FRUITS: [(u8, &str); 3] = [(1, "Apple"), (2, "Banana"), (3, "Cherry")];

struct Harness {
    searchable: bool,
    disabled: bool,
    selected: u8,
    changes: Rc<RefCell<Vec<u8>>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        div().size(px(400.)).pt(px(150.)).pl(px(50.)).child(
            Select::new("fruit")
                .options(FRUITS)
                .selected(self.selected)
                .searchable(self.searchable)
                .disabled(self.disabled)
                .accessibility_label("Fruit")
                .on_change(move |value, _, cx| {
                    view.update(cx, |harness, cx| {
                        harness.selected = *value;
                        harness.changes.borrow_mut().push(*value);
                        cx.notify();
                    });
                }),
        )
    }
}

fn open_window(
    cx: &mut TestAppContext,
    skin: Skin,
    disabled: bool,
) -> (&mut VisualTestContext, Rc<RefCell<Vec<u8>>>) {
    open_with(cx, skin, disabled, false)
}

fn open_with(
    cx: &mut TestAppContext,
    skin: Skin,
    disabled: bool,
    searchable: bool,
) -> (&mut VisualTestContext, Rc<RefCell<Vec<u8>>>) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let changes = Rc::new(RefCell::new(Vec::new()));
    let harness_changes = changes.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        searchable,
        disabled,
        selected: 1,
        changes: harness_changes,
    });
    draw(cx);
    (cx, changes)
}

/// Draws twice: a popup places itself with the bounds of the frame before.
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

fn option(index: usize) -> &'static str {
    Box::leak(format!("{OPTION_SELECTOR}-{index}").into_boxed_str())
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(option(0)).is_some()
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
fn a_click_opens_the_list_and_another_chooses(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Adwaita, false);
    assert!(!is_open(cx));
    click(cx, TRIGGER_SELECTOR);
    assert!(is_open(cx));
    click(cx, option(2));
    assert!(!is_open(cx));
    assert_eq!(*changes.borrow(), [3]);
}

#[gpui::test]
fn choosing_the_same_value_changes_nothing(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Adwaita, false);
    click(cx, TRIGGER_SELECTOR);
    click(cx, option(0));
    assert!(!is_open(cx));
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn the_keyboard_opens_moves_and_chooses(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Windows, false);
    cx.update(Window::focus_next);
    draw(cx);
    press(cx, "enter");
    assert!(is_open(cx));
    press(cx, "down");
    press(cx, "down");
    press(cx, "down");
    press(cx, "up");
    press(cx, "enter");
    assert!(!is_open(cx));
    assert_eq!(*changes.borrow(), [2]);
    // The focus is back on the trigger, so the keyboard opens the list again.
    press(cx, "down");
    assert!(is_open(cx));
}

#[gpui::test]
fn escape_closes_without_choosing(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Mac, false);
    click(cx, TRIGGER_SELECTOR);
    press(cx, "down");
    press(cx, "escape");
    assert!(!is_open(cx));
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn a_press_outside_or_on_the_trigger_closes(cx: &mut TestAppContext) {
    let (cx, changes) = open_window(cx, Skin::Adwaita, false);
    click(cx, TRIGGER_SELECTOR);
    cx.simulate_click(point(px(390.), px(390.)), Modifiers::default());
    draw(cx);
    assert!(!is_open(cx));
    click(cx, TRIGGER_SELECTOR);
    click(cx, TRIGGER_SELECTOR);
    assert!(!is_open(cx));
    assert!(changes.borrow().is_empty());
}

#[gpui::test]
fn a_disabled_select_does_not_open(cx: &mut TestAppContext) {
    let (cx, _) = open_window(cx, Skin::Adwaita, true);
    click(cx, TRIGGER_SELECTOR);
    assert!(!is_open(cx));
    cx.update(Window::focus_next);
    press(cx, "enter");
    assert!(!is_open(cx));
}

/// What a closed list shows.
const CLOSED: [usize; 0] = [];

/// The options in the list, by their place among all.
fn listed(cx: &mut VisualTestContext) -> Vec<usize> {
    (0..FRUITS.len())
        .filter(|&index| cx.debug_bounds(option(index)).is_some())
        .collect()
}

/// A window with a select with a search, active so that its field hears the keys.
fn open_search(
    cx: &mut TestAppContext,
    skin: Skin,
) -> (&mut VisualTestContext, Rc<RefCell<Vec<u8>>>) {
    let (cx, changes) = open_with(cx, skin, false, true);
    cx.update(|window, _| window.activate_window());
    draw(cx);
    (cx, changes)
}

fn type_text(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    draw(cx);
}

#[gpui::test]
fn a_search_narrows_the_list_and_enter_chooses(cx: &mut TestAppContext) {
    for skin in [Skin::Mac, Skin::Windows, Skin::Adwaita] {
        let (cx, changes) = open_search(cx, skin);
        click(cx, TRIGGER_SELECTOR);
        assert_eq!(listed(cx), [0, 1, 2], "{skin:?}");
        // Below the select, where the chosen option could not lie on it.
        let trigger = cx.debug_bounds(TRIGGER_SELECTOR).unwrap();
        let first = cx.debug_bounds(option(0)).unwrap();
        assert!(first.top() > trigger.bottom(), "{skin:?}");
        type_text(cx, "AN");
        assert_eq!(listed(cx), [1], "{skin:?}");
        press(cx, "enter");
        assert_eq!(listed(cx), CLOSED, "{skin:?}");
        assert_eq!(*changes.borrow(), [2], "{skin:?}");
        // The focus is back on the trigger, and the search is empty again.
        press(cx, "down");
        assert_eq!(listed(cx), [0, 1, 2], "{skin:?}");
    }
}

#[gpui::test]
fn the_arrows_walk_the_options_of_a_search(cx: &mut TestAppContext) {
    let (cx, changes) = open_search(cx, Skin::Adwaita);
    click(cx, TRIGGER_SELECTOR);
    // Apple, the chosen one, then down to Banana and Cherry.
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(*changes.borrow(), [3]);
}

#[gpui::test]
fn a_search_that_finds_nothing_says_so(cx: &mut TestAppContext) {
    let (cx, changes) = open_search(cx, Skin::Windows);
    click(cx, TRIGGER_SELECTOR);
    assert!(cx.debug_bounds(NO_RESULTS_SELECTOR).is_none());
    type_text(cx, "kiwi");
    assert_eq!(listed(cx), CLOSED);
    assert!(cx.debug_bounds(NO_RESULTS_SELECTOR).is_some());
    press(cx, "enter");
    assert!(changes.borrow().is_empty());
    press(cx, "escape");
    assert!(cx.debug_bounds(NO_RESULTS_SELECTOR).is_none());
}

#[gpui::test]
fn escape_leaves_a_search_for_the_select(cx: &mut TestAppContext) {
    let (cx, changes) = open_search(cx, Skin::Mac);
    click(cx, TRIGGER_SELECTOR);
    type_text(cx, "a");
    press(cx, "escape");
    assert_eq!(listed(cx), CLOSED);
    press(cx, "enter");
    assert_eq!(listed(cx), [0, 1, 2]);
    assert!(changes.borrow().is_empty());
}

/// A select between two buttons, in a window whose root moves the focus on Tab.
struct Neighbors {
    searchable: bool,
    clicks: Rc<RefCell<Vec<&'static str>>>,
}

impl Render for Neighbors {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let button = |name: &'static str| {
            let clicks = self.clicks.clone();
            Button::new(name)
                .label(name)
                .on_click(move |_, _, _| clicks.borrow_mut().push(name))
        };
        div()
            .size(px(400.))
            .pt(px(150.))
            .child(button("before"))
            .child(
                Select::new("fruit")
                    .options(FRUITS)
                    .selected(1)
                    .searchable(self.searchable),
            )
            .child(button("after"))
    }
}

#[gpui::test]
fn tab_from_the_open_list_goes_to_the_selects_neighbor(cx: &mut TestAppContext) {
    tab_goes_to_a_neighbor(cx, false);
}

#[gpui::test]
fn tab_from_a_search_goes_to_the_selects_neighbor(cx: &mut TestAppContext) {
    tab_goes_to_a_neighbor(cx, true);
}

fn tab_goes_to_a_neighbor(cx: &mut TestAppContext, searchable: bool) {
    cx.update(gpui::init);
    let clicks = Rc::new(RefCell::new(Vec::new()));
    let harness_clicks = clicks.clone();
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| Neighbors {
            searchable,
            clicks: harness_clicks,
        });
        Root::new(view, window, cx)
    });
    // Blur, which closes the list, is not heard in a window that is not active.
    cx.update(|window, _| window.activate_window());
    draw(cx);

    for (key, neighbor) in [("tab", "after"), ("shift-tab", "before")] {
        click(cx, TRIGGER_SELECTOR);
        assert!(is_open(cx), "{key}");
        press(cx, key);
        assert!(!is_open(cx), "{key}");
        press(cx, "enter");
        assert_eq!(clicks.borrow().last(), Some(&neighbor), "{key}");
    }
}
