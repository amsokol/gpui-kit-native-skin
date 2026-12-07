//! The tabs in a window: what they report, what the panel shows and how they lie.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    Bounds, Context, Element as _, InteractiveElement as _, IntoElement, KeyDownEvent, KeyUpEvent,
    Keystroke, Modifiers, ParentElement as _, Pixels, Render, Role, Styled as _, TestAppContext,
    VisualTestContext, Window, accesskit, div, px, rgb,
};

use super::look::tabs_look;
use super::{Tab, Tabs, panel};
use crate::draw::FOCUS_RING_SELECTOR;
use crate::look::Palette;
use crate::{Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

type Picked = Rc<RefCell<Vec<usize>>>;

#[derive(Clone, Copy)]
struct Setup {
    selected: usize,
    content: bool,
    padding: f32,
}

const SETUP: Setup = Setup {
    selected: 0,
    content: true,
    padding: 0.,
};

/// Three tabs, the last disabled.
struct Harness {
    setup: Setup,
    picked: Picked,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Setup {
            selected,
            content,
            padding,
        } = self.setup;
        let picked = self.picked.clone();
        let mut tabs = Tabs::new("tabs")
            .p(px(padding))
            .child(Tab::new().label("General"))
            .child(Tab::new().label("Much longer"))
            .child(Tab::new().label("Off").disabled(true))
            .selected_index(selected)
            .on_click(cx.listener(move |this, index: &usize, _, cx| {
                picked.borrow_mut().push(*index);
                this.setup.selected = *index;
                cx.notify();
            }));
        if content {
            let selector = format!("view-{selected}");
            tabs = tabs.content(div().debug_selector(move || selector).h(px(40.)));
        }
        div().w(px(600.)).h(px(400.)).child(tabs)
    }
}

fn open(cx: &mut TestAppContext, setup: Setup, skin: Skin) -> (&mut VisualTestContext, Picked) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let picked = Picked::default();
    let harness_picked = picked.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        setup,
        picked: harness_picked,
    });
    draw(cx);
    (cx, picked)
}

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
}

fn tab_bounds(cx: &mut VisualTestContext, index: usize) -> Bounds<Pixels> {
    let selector = [
        "native-skin-tab-0",
        "native-skin-tab-1",
        "native-skin-tab-2",
    ][index];
    cx.debug_bounds(selector).unwrap()
}

fn click(cx: &mut VisualTestContext, index: usize) {
    let at = tab_bounds(cx, index).center();
    cx.simulate_click(at, Modifiers::default());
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
    draw(cx);
}

/// Moves the focus as Tab does, which makes the keyboard the last input.
fn tab_key(cx: &mut VisualTestContext) {
    press(cx, "tab");
    cx.update(Window::focus_next);
    draw(cx);
}

/// The index of the tab that has the focus ring around it.
fn ringed(cx: &mut VisualTestContext) -> Option<usize> {
    let ring = cx.debug_bounds(FOCUS_RING_SELECTOR)?;
    (0..3).find(|&index| tab_bounds(cx, index).center() == ring.center())
}

#[gpui::test]
fn a_click_reports_the_tab_and_the_panel_follows(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, picked) = open(cx, SETUP, skin);
        assert!(cx.debug_bounds("view-0").is_some(), "{skin:?}");
        click(cx, 1);
        assert_eq!(picked.borrow().as_slice(), &[1], "{skin:?}");
        assert!(cx.debug_bounds("view-1").is_some(), "{skin:?}");
        assert!(cx.debug_bounds("view-0").is_none(), "{skin:?}");
        assert_eq!(ringed(cx), None, "{skin:?}");
    }
}

#[gpui::test]
fn a_disabled_tab_does_nothing(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, picked) = open(cx, SETUP, skin);
        click(cx, 2);
        assert!(picked.borrow().is_empty(), "{skin:?}");
        assert!(cx.debug_bounds("view-0").is_some(), "{skin:?}");
    }
}

#[gpui::test]
fn the_arrows_move_the_focus_and_enter_picks(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, picked) = open(cx, SETUP, skin);
        tab_key(cx);
        assert_eq!(ringed(cx), Some(0), "{skin:?}");
        press(cx, "right");
        assert_eq!(ringed(cx), Some(1), "{skin:?}");
        assert!(picked.borrow().is_empty(), "{skin:?}");
        press(cx, "enter");
        assert_eq!(picked.borrow().as_slice(), &[1], "{skin:?}");
        // The disabled tab is passed over.
        press(cx, "right");
        assert_eq!(ringed(cx), Some(0), "{skin:?}");
        press(cx, "space");
        assert_eq!(picked.borrow().as_slice(), &[1, 0], "{skin:?}");
    }
}

#[gpui::test]
fn an_index_that_no_tab_has_selects_none(cx: &mut TestAppContext) {
    let setup = Setup {
        selected: 7,
        ..SETUP
    };
    let (cx, _) = open(cx, setup, Skin::Mac);
    // No segment is on, so the lines beside the first stay.
    assert!(cx.debug_bounds("native-skin-separator").is_some());
    tab_key(cx);
    assert_eq!(ringed(cx), Some(0));
}

#[gpui::test]
fn the_row_and_the_panel_lie_as_the_systems(cx: &mut TestAppContext) {
    for (skin, row, panel_top, centered) in [
        (Skin::Mac, 24., 24., true),
        (Skin::Windows, 48., 48., false),
        (Skin::Adwaita, 34., 46., true),
    ] {
        let (cx, _) = open(cx, SETUP, skin);
        let list = cx.debug_bounds("native-skin-tabs").unwrap();
        let panel = cx.debug_bounds("native-skin-tab-panel").unwrap();
        assert_eq!(list.size.height, px(row), "{skin:?}");
        assert_eq!(panel.top(), px(panel_top), "{skin:?}");
        assert_eq!(panel.size.width, px(600.), "{skin:?}");
        if centered {
            assert!((list.center().x - px(300.)).abs() <= px(0.5), "{skin:?}");
        } else {
            assert_eq!(list.left(), px(0.), "{skin:?}");
            assert_eq!(tab_bounds(cx, 0).left(), px(8.), "{skin:?}");
        }
    }
}

#[gpui::test]
fn what_lies_behind_the_panel_follows_a_padding_of_the_application(cx: &mut TestAppContext) {
    for (skin, under_the_row) in [(Skin::Mac, 12.), (Skin::Windows, 48.)] {
        let setup = Setup {
            padding: 10.,
            ..SETUP
        };
        let (cx, _) = open(cx, setup, skin);
        let list = cx.debug_bounds("native-skin-tabs").unwrap();
        let backdrop = cx.debug_bounds("native-skin-tab-backdrop").unwrap();
        let panel = cx.debug_bounds("native-skin-tab-panel").unwrap();
        assert_eq!(list.top(), px(10.), "{skin:?}");
        assert_eq!(backdrop.top() - list.top(), px(under_the_row), "{skin:?}");
        assert_eq!(backdrop.left(), panel.left(), "{skin:?}");
        assert_eq!(backdrop.bottom(), panel.bottom(), "{skin:?}");
    }
}

#[gpui::test]
fn without_content_there_is_no_panel(cx: &mut TestAppContext) {
    let setup = Setup {
        content: false,
        ..SETUP
    };
    let (cx, picked) = open(cx, setup, Skin::Windows);
    assert!(cx.debug_bounds("native-skin-tab-panel").is_none());
    click(cx, 1);
    assert_eq!(picked.borrow().as_slice(), &[1]);
}

/// The roles of the row and of its tabs are the base's, which tests them.
#[test]
fn the_panel_is_a_tab_panel_named_by_its_tab() {
    let panel = panel("panel".into(), Some("General".into()));
    assert_eq!(panel.a11y_role(), Some(Role::TabPanel));
    let mut node = accesskit::Node::new(Role::TabPanel);
    panel.write_a11y_info(&mut node);
    assert_eq!(node.label(), Some("General"));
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
fn each_skin_marks_the_selected_tab_and_frames_the_panel_its_own_way() {
    for dark in [false, true] {
        let mac = tabs_look(Skin::Mac, palette(dark));
        assert_ne!(mac.segments.on.rest, mac.segments.off.rest);
        assert!(mac.segments.pill.is_none());
        assert_eq!(mac.segments.track.a, 1.);
        assert!(mac.face.is_some_and(|face| face.line.is_none()));

        let windows = tabs_look(Skin::Windows, palette(dark));
        assert_eq!(windows.segments.on.rest, windows.segments.off.rest);
        assert!(windows.segments.pill.is_some());
        assert!(windows.face.is_some_and(|face| face.line.is_some()));

        let adwaita = tabs_look(Skin::Adwaita, palette(dark));
        assert_ne!(adwaita.segments.on.rest, adwaita.segments.off.rest);
        assert_eq!(adwaita.segments.shadow.len(), 2);
        assert!(adwaita.face.is_none());
    }
}

#[test]
fn a_disabled_tab_looks_disabled() {
    for skin in SKINS {
        for dark in [false, true] {
            let segments = tabs_look(skin, palette(dark)).segments;
            assert_ne!(segments.off.disabled, segments.off.rest, "{skin:?} {dark}");
        }
    }
}
