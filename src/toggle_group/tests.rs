//! The group in a window: what it reports, and how its segments lie.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Bounds, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers,
    ParentElement as _, Pixels, Render, Styled as _, TestAppContext, VisualTestContext, Window,
    div, point, px, rgb,
};

use super::look::segmented_look;
use super::{ToggleGroup, next_values};
use crate::draw::FOCUS_RING_SELECTOR;
use crate::look::Palette;
use crate::{Skin, Toggle, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

type Changes = Rc<RefCell<Vec<Vec<bool>>>>;

#[derive(Clone, Copy, PartialEq)]
enum Disabled {
    Nothing,
    Group,
    SecondToggle,
}

#[derive(Clone)]
struct Setup {
    values: [bool; 3],
    single: bool,
    segmented: bool,
    disabled: Disabled,
}

const SETUP: Setup = Setup {
    values: [true, false, false],
    single: true,
    segmented: true,
    disabled: Disabled::Nothing,
};

struct Harness {
    setup: Setup,
    changes: Changes,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let Setup {
            values: [first, second, third],
            single,
            segmented,
            disabled,
        } = self.setup;
        let changes = self.changes.clone();
        let mut group = ToggleGroup::new("group")
            .child(Toggle::new("a").label("A").checked(first).w(px(60.)))
            .child(
                Toggle::new("b")
                    .label("Much longer")
                    .checked(second)
                    .disabled(disabled == Disabled::SecondToggle),
            )
            .child(Toggle::new("c").label("C").checked(third))
            .disabled(disabled == Disabled::Group)
            .on_click(move |values, _, _| changes.borrow_mut().push(values.clone()));
        if single {
            group = group.single();
        }
        if segmented {
            group = group.segmented();
        }
        div().flex().items_start().size(px(600.)).child(group)
    }
}

fn open(cx: &mut TestAppContext, setup: Setup, skin: Skin) -> (&mut VisualTestContext, Changes) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let changes = Changes::default();
    let harness_changes = changes.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        setup,
        changes: harness_changes,
    });
    draw(cx);
    (cx, changes)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn segment(cx: &mut VisualTestContext, index: usize) -> Bounds<Pixels> {
    let selector = [
        "native-skin-segment-0",
        "native-skin-segment-1",
        "native-skin-segment-2",
    ][index];
    cx.debug_bounds(selector).unwrap()
}

fn click(cx: &mut VisualTestContext, index: usize) {
    let at = segment(cx, index).center();
    cx.simulate_click(at, Modifiers::default());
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

#[test]
fn a_single_group_has_at_most_one_on() {
    let on_first = [true, false, false];
    assert_eq!(next_values(&on_first, 1, true), [false, true, false]);
    assert_eq!(next_values(&on_first, 0, true), [false, false, false]);
}

#[test]
fn another_group_changes_the_clicked_value_alone() {
    let on_first = [true, false, false];
    assert_eq!(next_values(&on_first, 2, false), [true, false, true]);
    assert_eq!(next_values(&on_first, 0, false), [false, false, false]);
    assert_eq!(next_values(&on_first, 3, false), on_first);
}

#[gpui::test]
fn a_click_reports_every_value(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, changes) = open(cx, SETUP, skin);
        click(cx, 2);
        click(cx, 0);
        assert_eq!(
            changes.borrow().as_slice(),
            &[vec![false, false, true], vec![false, false, false]],
            "{skin:?}"
        );
    }
}

#[gpui::test]
fn the_buttons_of_a_group_not_segmented_report_the_same(cx: &mut TestAppContext) {
    let setup = Setup {
        single: false,
        segmented: false,
        ..SETUP
    };
    let (cx, changes) = open(cx, setup, Skin::Windows);
    assert!(cx.debug_bounds("native-skin-segment-0").is_none());
    // The first button is 60 px wide.
    cx.simulate_click(point(px(30.), px(16.)), Modifiers::default());
    assert_eq!(changes.borrow().as_slice(), &[vec![false, false, false]]);
}

#[gpui::test]
fn enter_and_space_work_on_each_segment_in_turn(cx: &mut TestAppContext) {
    let (cx, changes) = open(cx, SETUP, Skin::Adwaita);
    tab(cx);
    assert!(cx.debug_bounds(FOCUS_RING_SELECTOR).is_some());
    press(cx, "space");
    tab(cx);
    press(cx, "enter");
    assert_eq!(
        changes.borrow().as_slice(),
        &[vec![false, false, false], vec![false, true, false]]
    );
}

#[gpui::test]
fn a_disabled_group_and_a_disabled_toggle_do_nothing(cx: &mut TestAppContext) {
    for segmented in [true, false] {
        let setup = Setup {
            segmented,
            disabled: Disabled::Group,
            ..SETUP
        };
        let (cx, changes) = open(cx, setup, Skin::Mac);
        cx.simulate_click(point(px(30.), px(10.)), Modifiers::default());
        tab(cx);
        cx.update(|window, cx| assert!(window.focused(cx).is_none()));
        assert!(changes.borrow().is_empty());
    }
    let setup = Setup {
        disabled: Disabled::SecondToggle,
        ..SETUP
    };
    let (cx, changes) = open(cx, setup, Skin::Mac);
    click(cx, 1);
    assert!(changes.borrow().is_empty());
    click(cx, 2);
    assert_eq!(changes.borrow().len(), 1);
}

#[gpui::test]
fn the_group_is_as_high_as_the_systems(cx: &mut TestAppContext) {
    for (skin, group, inside) in [
        (Skin::Mac, 24., 24.),
        (Skin::Windows, 32., 32.),
        (Skin::Adwaita, 34., 28.),
    ] {
        let (cx, _) = open(cx, SETUP, skin);
        let bounds = cx.debug_bounds("native-skin-toggle-group").unwrap();
        assert_eq!(bounds.size.height, px(group), "{skin:?}");
        assert_eq!(segment(cx, 2).size.height, px(inside), "{skin:?}");
        // A toggle's own style holds in a segment too.
        assert!(skin == Skin::Windows || segment(cx, 0).size.width == px(60.));
    }
}

#[gpui::test]
fn windows_segments_are_as_wide_as_the_widest(cx: &mut TestAppContext) {
    let setup = Setup {
        values: [false; 3],
        ..SETUP
    };
    let (cx, _) = open(cx, setup, Skin::Windows);
    let widest = segment(cx, 1).size.width;
    assert!(widest > px(80.), "{widest:?}");
    assert_eq!(segment(cx, 2).size.width, widest);
    // The first has a width of its own, in a column as wide as the others.
    assert_eq!(segment(cx, 0).size.width, px(60.));
    assert_eq!(
        segment(cx, 1).left() - segment(cx, 0).left(),
        widest + px(1.)
    );
    assert_eq!(segment(cx, 2).left() - segment(cx, 1).right(), px(1.));
}

#[gpui::test]
fn no_line_lies_beside_a_segment_that_is_on(cx: &mut TestAppContext) {
    for (values, lines) in [
        ([false, true, false], false),
        ([true, false, true], false),
        ([true, false, false], true),
        ([false, false, false], true),
    ] {
        let setup = Setup { values, ..SETUP };
        let (cx, _) = open(cx, setup, Skin::Mac);
        assert_eq!(
            cx.debug_bounds("native-skin-separator").is_some(),
            lines,
            "{values:?}"
        );
    }
    let setup = Setup {
        values: [false; 3],
        ..SETUP
    };
    let (cx, _) = open(cx, setup, Skin::Windows);
    assert!(cx.debug_bounds("native-skin-separator").is_none());
}

fn palette(dark: bool) -> Palette {
    Palette {
        dark,
        accent: rgb(0x00E9_5420).into(),
        accent_foreground: gpui::white(),
        background: if dark { gpui::black() } else { gpui::white() },
    }
}

#[test]
fn a_segment_shows_its_value_and_state() {
    for skin in SKINS {
        for dark in [false, true] {
            let look = segmented_look(skin, palette(dark));
            let at = format!("{skin:?} {dark}");
            assert_ne!(look.on.rest, look.off.rest, "{at}");
            assert_ne!(look.off.pressed, look.off.rest, "{at}");
            for states in [look.off, look.on] {
                assert!(
                    look.disabled_opacity < 1. || states.disabled != states.rest,
                    "{at}"
                );
            }
        }
    }
}

#[test]
fn each_skin_marks_the_segment_that_is_on_its_own_way() {
    for dark in [false, true] {
        let mac = segmented_look(Skin::Mac, palette(dark));
        assert_ne!(mac.on.rest.background, mac.off.rest.background);
        assert!(mac.pill.is_none() && mac.shadow.is_empty());

        let windows = segmented_look(Skin::Windows, palette(dark));
        assert!(windows.pill.is_some() && windows.edge.is_some());

        let adwaita = segmented_look(Skin::Adwaita, palette(dark));
        assert_eq!(adwaita.shadow.len(), 2);
        assert!(adwaita.pill.is_none());
    }
}
