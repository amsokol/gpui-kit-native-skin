//! The popover in a window: opening and closing, the focus, and where the panel goes.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    Anchor, Bounds, Context, FocusHandle, InteractiveElement as _, IntoElement, Modifiers,
    ParentElement as _, Pixels, Render, StatefulInteractiveElement as _, Styled as _,
    TestAppContext, VisualTestContext, Window, div, px, size,
};

use super::look::popover_look;
use super::{PANEL_SELECTOR, Popover, PopoverTrigger, TRIGGER_SELECTOR, arrow_fill, make_room};
use crate::look::Palette;
use crate::menu::list::OPTION_SELECTOR;
use crate::{Button, Select, Skin, Toggle, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

const DONE_SELECTOR: &str = "popover-test-done";

/// Which control opens it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Button,
    Toggle,
}

const KINDS: [Kind; 2] = [Kind::Button, Kind::Toggle];

#[derive(Clone, Copy)]
struct Setup {
    /// Where the trigger's top left corner is.
    at: (f32, f32),
    anchor: Option<Anchor>,
    arrow: bool,
    disabled: bool,
    kind: Kind,
    open: Option<bool>,
    closable: bool,
}

const SETUP: Setup = Setup {
    at: (250., 180.),
    anchor: None,
    arrow: true,
    disabled: false,
    kind: Kind::Button,
    open: None,
    closable: true,
};

#[derive(Default)]
struct Heard {
    changes: Vec<bool>,
    chosen: Vec<u8>,
}

struct Harness {
    setup: Setup,
    other: FocusHandle,
    heard: Rc<RefCell<Heard>>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let setup = self.setup;
        let (changed, chosen) = (self.heard.clone(), self.heard.clone());
        let trigger: PopoverTrigger = if setup.kind == Kind::Toggle {
            Toggle::new("trigger")
                .label("More")
                .disabled(setup.disabled)
                .into()
        } else {
            Button::new("trigger")
                .label("More")
                .disabled(setup.disabled)
                .into()
        };
        let mut popover = Popover::new("popover")
            .trigger(trigger)
            .arrow(setup.arrow)
            .overlay_closable(setup.closable)
            .on_open_change(move |open, _, _| changed.borrow_mut().changes.push(*open))
            .content(move |_, _, cx| {
                let popover = cx.entity();
                let done = div()
                    .id("done")
                    .debug_selector(|| DONE_SELECTOR.to_owned())
                    .size(px(20.))
                    .on_click(move |_, window, cx| {
                        popover.update(cx, |popover, cx| popover.dismiss(window, cx));
                    });
                div().w(px(160.)).h(px(80.)).child(done).child(
                    Select::new("fruit")
                        .options([(1_u8, "Apple"), (2, "Banana")])
                        .selected(1_u8)
                        .accessibility_label("Fruit")
                        .on_change(move |value, _, _| chosen.borrow_mut().chosen.push(*value)),
                )
            });
        if let Some(anchor) = setup.anchor {
            popover = popover.anchor(anchor);
        }
        if let Some(open) = setup.open {
            popover = popover.open(open);
        }
        div()
            .size_full()
            .relative()
            .child(div().id("other").track_focus(&self.other).size(px(10.)))
            .child(
                div()
                    .absolute()
                    .left(px(setup.at.0))
                    .top(px(setup.at.1))
                    .child(popover),
            )
    }
}

fn open(
    cx: &mut TestAppContext,
    skin: Skin,
    setup: Setup,
) -> (&mut VisualTestContext, Rc<RefCell<Heard>>, FocusHandle) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let heard = Rc::new(RefCell::new(Heard::default()));
    let kept = heard.clone();
    let (harness, cx) = cx.add_window_view(move |_, cx| Harness {
        setup,
        other: cx.focus_handle(),
        heard: kept,
    });
    cx.simulate_resize(size(px(600.), px(400.)));
    let other = harness.read_with(cx, |harness, _| harness.other.clone());
    cx.update(|window, cx| {
        window.activate_window();
        other.focus(window, cx);
    });
    draw(cx);
    (cx, heard, other)
}

/// Draws a few times: the panel places itself with the bounds of the frame before.
fn draw(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn shown(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(PANEL_SELECTOR).is_some()
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).unwrap()
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = bounds(cx, selector).center();
    cx.simulate_click(at, Modifiers::default());
    draw(cx);
}

fn press_outside(cx: &mut VisualTestContext) {
    cx.simulate_click(gpui::point(px(560.), px(20.)), Modifiers::default());
    draw(cx);
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    draw(cx);
}

fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

#[gpui::test]
fn a_press_opens_it_and_another_one_closes_it(cx: &mut TestAppContext) {
    for kind in KINDS {
        let (cx, heard, _) = open(cx, Skin::Adwaita, Setup { kind, ..SETUP });
        assert!(!shown(cx));
        click(cx, TRIGGER_SELECTOR);
        assert!(shown(cx), "{kind:?}");
        click(cx, TRIGGER_SELECTOR);
        assert!(!shown(cx), "{kind:?}");
        assert_eq!(heard.borrow().changes, [true, false], "{kind:?}");
    }
}

#[gpui::test]
fn escape_and_a_press_outside_close_it(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, heard, _) = open(cx, skin, SETUP);
        click(cx, TRIGGER_SELECTOR);
        let before = focused(cx);
        press(cx, "escape");
        assert!(!shown(cx), "{skin:?}");
        // The focus goes back to what had it as the popover opened.
        assert_ne!(focused(cx), before, "{skin:?}");
        assert!(focused(cx).is_some(), "{skin:?}");
        click(cx, TRIGGER_SELECTOR);
        press_outside(cx);
        assert!(!shown(cx), "{skin:?}");
        assert_eq!(heard.borrow().changes, [true, false, true, false]);
    }
}

#[gpui::test]
fn enter_and_space_open_it_from_the_keyboard(cx: &mut TestAppContext) {
    for key in ["enter", "space"] {
        let (cx, _, other) = open(cx, Skin::Windows, SETUP);
        cx.update(Window::focus_next);
        draw(cx);
        let trigger = focused(cx);
        assert_ne!(trigger, Some(other), "{key}");
        press(cx, key);
        assert!(shown(cx), "{key}");
        press(cx, "escape");
        assert!(!shown(cx), "{key}");
        assert_eq!(focused(cx), trigger, "{key}");
    }
}

#[gpui::test]
fn it_may_stay_open_under_a_press_outside(cx: &mut TestAppContext) {
    let setup = Setup {
        closable: false,
        ..SETUP
    };
    let (cx, _, _) = open(cx, Skin::Mac, setup);
    click(cx, TRIGGER_SELECTOR);
    press_outside(cx);
    assert!(shown(cx));
}

#[gpui::test]
fn the_application_may_hold_whether_it_is_open(cx: &mut TestAppContext) {
    let setup = Setup {
        open: Some(false),
        ..SETUP
    };
    let (cx, heard, _) = open(cx, Skin::Mac, setup);
    click(cx, TRIGGER_SELECTOR);
    // It asks, and the application has not agreed.
    assert!(!shown(cx));
    assert_eq!(heard.borrow().changes, [true]);

    let setup = Setup {
        open: Some(true),
        ..SETUP
    };
    let (cx, _, _) = self::open(cx, Skin::Mac, setup);
    assert!(shown(cx));
}

#[gpui::test]
fn a_disabled_trigger_opens_nothing(cx: &mut TestAppContext) {
    for kind in KINDS {
        let setup = Setup {
            disabled: true,
            kind,
            ..SETUP
        };
        let (cx, heard, _) = open(cx, Skin::Windows, setup);
        let wrapper = cx.debug_bounds(TRIGGER_SELECTOR);
        assert!(wrapper.is_none(), "{kind:?}");
        // Where the trigger is.
        cx.simulate_click(gpui::point(px(260.), px(190.)), Modifiers::default());
        draw(cx);
        assert!(!shown(cx), "{kind:?}");
        assert!(heard.borrow().changes.is_empty(), "{kind:?}");
    }
}

#[gpui::test]
fn choosing_in_a_select_inside_keeps_it_open(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, heard, _) = open(cx, skin, SETUP);
        click(cx, TRIGGER_SELECTOR);
        click(cx, "native-skin-select");
        let option = Box::leak(format!("{OPTION_SELECTOR}-1").into_boxed_str());
        click(cx, option);
        assert_eq!(heard.borrow().chosen, [2], "{skin:?}");
        assert!(shown(cx), "{skin:?}");
    }
}

#[gpui::test]
fn it_opens_on_the_side_of_its_system(cx: &mut TestAppContext) {
    // The gap is the arrow's height, where the system's popover has one.
    for (skin, below, gap) in [
        (Skin::Mac, true, 6.5),
        (Skin::Windows, false, 4.),
        (Skin::Adwaita, true, 12.),
    ] {
        let (cx, _, _) = open(cx, skin, SETUP);
        click(cx, TRIGGER_SELECTOR);
        let (trigger, panel) = (bounds(cx, TRIGGER_SELECTOR), bounds(cx, PANEL_SELECTOR));
        let between = if below {
            panel.top() - trigger.bottom()
        } else {
            trigger.top() - panel.bottom()
        };
        assert!((between - px(gap)).abs() <= px(1.), "{skin:?} {between:?}");
        assert!((panel.center().x - trigger.center().x).abs() <= px(1.));
    }
}

#[gpui::test]
fn without_the_arrow_it_comes_closer(cx: &mut TestAppContext) {
    let setup = Setup {
        arrow: false,
        ..SETUP
    };
    let (cx, _, _) = open(cx, Skin::Adwaita, setup);
    click(cx, TRIGGER_SELECTOR);
    let (trigger, panel) = (bounds(cx, TRIGGER_SELECTOR), bounds(cx, PANEL_SELECTOR));
    assert!((panel.top() - trigger.bottom()).abs() <= px(1.));
}

#[gpui::test]
fn an_anchor_puts_it_to_a_side(cx: &mut TestAppContext) {
    let setup = Setup {
        anchor: Some(Anchor::LeftCenter),
        ..SETUP
    };
    let (cx, _, _) = open(cx, Skin::Adwaita, setup);
    click(cx, TRIGGER_SELECTOR);
    let (trigger, panel) = (bounds(cx, TRIGGER_SELECTOR), bounds(cx, PANEL_SELECTOR));
    assert!(panel.left() >= trigger.right());
}

#[gpui::test]
fn with_no_room_it_goes_to_the_other_side(cx: &mut TestAppContext) {
    // Below the trigger for GNOME, above it for Windows: neither has room.
    for (skin, at) in [(Skin::Adwaita, (250., 360.)), (Skin::Windows, (250., 8.))] {
        let (cx, _, _) = open(cx, skin, Setup { at, ..SETUP });
        click(cx, TRIGGER_SELECTOR);
        let (trigger, panel) = (bounds(cx, TRIGGER_SELECTOR), bounds(cx, PANEL_SELECTOR));
        let clear = panel.bottom() <= trigger.top() || panel.top() >= trigger.bottom();
        assert!(clear, "{skin:?} {panel:?} {trigger:?}");
    }
}

#[gpui::test]
fn what_it_holds_can_close_it(cx: &mut TestAppContext) {
    let (cx, heard, _) = open(cx, Skin::Mac, SETUP);
    click(cx, TRIGGER_SELECTOR);
    click(cx, DONE_SELECTOR);
    assert!(!shown(cx));
    assert_eq!(heard.borrow().changes, [true, false]);
}

#[gpui::test]
fn a_trigger_disabled_while_open_closes_it_and_keeps_the_focus(cx: &mut TestAppContext) {
    for kind in KINDS {
        let (cx, heard, _) = open(cx, Skin::Adwaita, Setup { kind, ..SETUP });
        let harness = cx
            .update(|window, _| window.root::<Harness>().flatten())
            .unwrap();
        let disable = |cx: &mut VisualTestContext, disabled| {
            harness.update(cx, |harness, cx| {
                harness.setup.disabled = disabled;
                cx.notify();
            });
            draw(cx);
        };
        cx.update(Window::focus_next);
        draw(cx);
        let trigger = focused(cx);
        press(cx, "enter");
        assert!(shown(cx), "{kind:?}");

        disable(cx, true);
        assert!(!shown(cx), "{kind:?}");
        assert_eq!(focused(cx), trigger, "{kind:?}");
        // Not the user's doing, so the application hears of no change.
        assert_eq!(heard.borrow().changes, [true], "{kind:?}");

        disable(cx, false);
        assert!(!shown(cx), "{kind:?}");
    }
}

#[test]
fn the_arrow_takes_the_color_the_panel_is_given() {
    let palette = Palette {
        dark: false,
        accent: gpui::blue(),
        accent_foreground: gpui::white(),
        background: gpui::white(),
    };
    let look = popover_look(Skin::Adwaita, palette);
    let mut popover = Popover::new("popover");
    assert_eq!(arrow_fill(popover.style(), &look), look.background.into());
    let mut popover = popover.bg(gpui::red());
    assert_eq!(arrow_fill(popover.style(), &look), gpui::red().into());
}

#[test]
fn a_low_panel_has_the_same_corners_on_every_side() {
    let palette = Palette {
        dark: false,
        accent: gpui::blue(),
        accent_foreground: gpui::white(),
        background: gpui::white(),
    };
    for anchor in [Anchor::LeftCenter, Anchor::TopCenter] {
        let mut look = popover_look(Skin::Mac, palette);
        let arrow = look.arrow.unwrap();
        make_room(&mut look, arrow, anchor, Some(size(px(168.), px(38.))));
        assert!((look.radius - 8.).abs() < 0.01, "{anchor:?}");
    }
}

/// An open popover with next to nothing in it.
struct Small {
    skin: Skin,
    anchor: Anchor,
}

impl Render for Small {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().relative().child(
            div().absolute().left(px(250.)).top(px(180.)).child(
                Popover::new("small")
                    .skin(self.skin)
                    .anchor(self.anchor)
                    .default_open(true)
                    .trigger(Button::new("small-trigger").label("More"))
                    .child(div().size(px(10.))),
            ),
        )
    }
}

#[gpui::test]
fn the_edge_with_the_arrow_is_never_too_short_for_it(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    // Two corners, the Mac's smallest, and the arrow: no longer than that.
    for (skin, edge) in [(Skin::Mac, 38.), (Skin::Adwaita, 54.)] {
        for (anchor, upright) in [(Anchor::LeftCenter, true), (Anchor::TopCenter, false)] {
            let (_, cx) = cx.add_window_view(move |_, _| Small { skin, anchor });
            cx.simulate_resize(size(px(600.), px(400.)));
            draw(cx);
            let panel = bounds(cx, PANEL_SELECTOR);
            let long = if upright {
                panel.size.height
            } else {
                panel.size.width
            };
            assert!(
                (f32::from(long) - edge).abs() <= 0.5,
                "{skin:?} {anchor:?} {long:?}"
            );
        }
    }
}
