//! The dialog and the alert in a window: opening, answering, the focus and the shape.

use std::{cell::RefCell, rc::Rc, time::Duration};

use gpui::base::test_support::snapshots;
use gpui::base::{DialogChangeReason, DialogHandle, Root};
use gpui::prelude::*;
use gpui::{
    Bounds, Context, IntoElement, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, Pixels, Render,
    Role, TestAppContext, VisualTestContext, Window, div, point, px, rgb,
};

use super::look::{Row, dialog_look};
use super::{AlertDialog, Dialog, DialogAction, DialogClose};
use crate::look::Palette;
use crate::{Button, Select, Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

const SURFACE: &str = "native-skin-dialog-surface";
const FIRST: &str = "native-skin-dialog-button-0";
const SECOND: &str = "native-skin-dialog-button-1";
const CLOSE: &str = "native-skin-dialog-close";

type Log = Rc<RefCell<Vec<String>>>;

#[derive(Clone, Copy, PartialEq)]
enum Opened {
    /// By the dialog's own trigger.
    Trigger,
    /// By a button of the application, which holds whether it is open.
    Application,
    /// The same, and the dialog is drawn only while open.
    DrawnWhileOpen,
    /// The same, and the application never closes it.
    Stubborn,
    Handle,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Shown {
    Dialog,
    /// An alert with OK and Cancel.
    Question,
    /// An alert with OK alone.
    Message,
}

#[derive(Clone, Copy)]
struct Setup {
    shown: Shown,
    refuses: bool,
    overlay_closable: bool,
    close_button: Option<bool>,
    opened: Opened,
    long_words: bool,
}

const DIALOG: Setup = Setup {
    shown: Shown::Dialog,
    refuses: false,
    overlay_closable: false,
    close_button: None,
    opened: Opened::Trigger,
    long_words: false,
};

const ALERT: Setup = Setup {
    shown: Shown::Question,
    ..DIALOG
};

struct Harness {
    setup: Setup,
    open: bool,
    handle: DialogHandle,
    log: Log,
}

fn note(log: &Log, text: &str) {
    log.borrow_mut().push(text.to_owned());
}

/// Gives `dialog` the callbacks and the way of opening that `$harness` asks for.
macro_rules! wired {
    ($dialog:expr, $harness:expr, $cx:expr) => {{
        let setup = $harness.setup;
        let (ok, cancel, close, change) = (
            $harness.log.clone(),
            $harness.log.clone(),
            $harness.log.clone(),
            $harness.log.clone(),
        );
        let view = $cx.entity();
        let dialog = $dialog
            .title("Delete it?")
            .on_ok(move |_, _, _| {
                note(&ok, "ok");
                !setup.refuses
            })
            .on_cancel(move |_, _, _| {
                note(&cancel, "cancel");
                !setup.refuses
            })
            .on_close(move |_, _, _| note(&close, "close"))
            .on_open_change(move |open, reason, _, cx| {
                note(&change, &format!("{open} {reason:?}"));
                view.update(cx, |harness, cx| {
                    if harness.setup.opened != Opened::Stubborn {
                        harness.open = open;
                    }
                    cx.notify();
                });
            });
        let dialog = match setup.close_button {
            Some(close_button) => dialog.close_button(close_button),
            None => dialog,
        };
        match setup.opened {
            Opened::Trigger => dialog.trigger(Button::new("open").label("Open")),
            Opened::Handle => dialog.handle($harness.handle.clone()),
            _ => dialog.open($harness.open),
        }
    }};
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let setup = self.setup;
        let dialog = match setup.shown {
            Shown::Question | Shown::Message => {
                let dialog = AlertDialog::new("dialog")
                    .description("It cannot be brought back.")
                    .show_cancel(setup.shown == Shown::Question);
                let dialog = if setup.long_words {
                    dialog
                        .ok_text("Delete for good")
                        .cancel_text("Keep my files")
                } else {
                    dialog
                };
                wired!(dialog, self, cx).into_any_element()
            }
            Shown::Dialog => {
                let (inside, yes) = (self.log.clone(), self.log.clone());
                let dialog = Dialog::new("dialog")
                    .overlay_closable(setup.overlay_closable)
                    .child(
                        Button::new("inside")
                            .label("Inside")
                            .on_click(move |_, _, _| note(&inside, "inside")),
                    )
                    .child(
                        Select::new("fruit")
                            .options([(1, "Apple"), (2, "Banana")])
                            .selected(1),
                    )
                    .footer(DialogClose::new().trigger(|button| button.label("No")))
                    .footer(DialogAction::new().trigger(move |button| {
                        button
                            .label("Yes")
                            .on_click(move |_, _, _| note(&yes, "yes"))
                    }));
                wired!(dialog, self, cx).into_any_element()
            }
        };
        let drawn = setup.opened != Opened::DrawnWhileOpen || self.open;
        let (before, outside) = (self.log.clone(), self.log.clone());
        let view = cx.entity();
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_start()
            .when(drawn, |this| this.child(dialog))
            .child(
                div().debug_selector(|| "before".to_owned()).child(
                    Button::new("before")
                        .label("Before")
                        .on_click(move |_, _, cx| {
                            note(&before, "before");
                            view.update(cx, |harness, cx| {
                                harness.open = true;
                                cx.notify();
                            });
                        }),
                ),
            )
            .child(
                Button::new("outside")
                    .label("Outside")
                    .on_click(move |_, _, _| note(&outside, "outside")),
            )
    }
}

fn open_window(
    cx: &mut TestAppContext,
    skin: Skin,
    setup: Setup,
) -> (&mut VisualTestContext, Log, DialogHandle) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let log = Log::default();
    let handle = DialogHandle::new(false);
    let (harness_log, harness_handle) = (log.clone(), handle.clone());
    let (_, cx) = cx.add_window_view(move |window, cx| {
        let view = cx.new(|_| Harness {
            setup,
            open: false,
            handle: harness_handle,
            log: harness_log,
        });
        Root::new(view, window, cx)
    });
    draw(cx);
    (cx, log, handle)
}

/// Draws a few times, past the dialog's appearing and what it defers.
fn draw(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
        cx.executor().advance_clock(Duration::from_millis(200));
    }
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

/// Clicks the trigger, which is first in the window.
fn click_trigger(cx: &mut VisualTestContext) {
    cx.simulate_click(point(px(10.), px(10.)), Modifiers::default());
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

fn is_open(cx: &mut VisualTestContext) -> bool {
    cx.debug_bounds(SURFACE).is_some()
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).unwrap()
}

fn taken(log: &Log) -> Vec<String> {
    std::mem::take(&mut *log.borrow_mut())
}

#[gpui::test]
fn the_trigger_opens_a_dialog_that_is_not_drawn_before(cx: &mut TestAppContext) {
    let (cx, log, _) = open_window(cx, Skin::Mac, DIALOG);
    assert!(!is_open(cx));
    assert!(cx.debug_bounds("native-skin-dialog-backdrop").is_none());

    click_trigger(cx);
    assert!(is_open(cx));
    assert!(cx.debug_bounds("native-skin-dialog-backdrop").is_some());
    let reason = DialogChangeReason::TriggerPress;
    assert_eq!(taken(&log), [format!("true {reason:?}")]);
}

#[gpui::test]
fn escape_cancels_and_gives_the_focus_back(cx: &mut TestAppContext) {
    for setup in [DIALOG, ALERT] {
        let (cx, log, _) = open_window(cx, Skin::Adwaita, setup);
        click_trigger(cx);
        taken(&log);

        press(cx, "escape");
        assert!(!is_open(cx));
        assert_eq!(taken(&log), ["cancel", "false Cancel", "close"]);

        // The trigger has the focus again, so Space presses it.
        press(cx, "space");
        assert!(is_open(cx));
    }
}

#[gpui::test]
fn enter_confirms_unless_the_application_refuses(cx: &mut TestAppContext) {
    let (cx, log, _) = open_window(cx, Skin::Windows, ALERT);
    click_trigger(cx);
    taken(&log);
    press(cx, "enter");
    assert!(!is_open(cx));
    assert_eq!(taken(&log), ["ok", "false Confirm", "close"]);

    let refuses = Setup {
        refuses: true,
        ..ALERT
    };
    let (cx, log, _) = open_window(cx, Skin::Windows, refuses);
    click_trigger(cx);
    taken(&log);
    press(cx, "enter");
    press(cx, "escape");
    assert!(is_open(cx));
    assert_eq!(taken(&log), ["ok", "cancel"]);
}

#[gpui::test]
fn the_buttons_of_an_alert_lie_in_the_systems_order(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, log, _) = open_window(cx, skin, ALERT);
        let (left, right) = if skin == Skin::Windows {
            ("ok", "cancel")
        } else {
            ("cancel", "ok")
        };
        for (selector, expected) in [(FIRST, left), (SECOND, right)] {
            click_trigger(cx);
            taken(&log);
            assert!(bounds(cx, FIRST).right() < bounds(cx, SECOND).left());
            click(cx, selector);
            assert!(!is_open(cx), "{skin:?}");
            assert_eq!(taken(&log).first().map(String::as_str), Some(expected));
        }
    }
}

#[gpui::test]
fn an_alert_has_cancel_only_on_request(cx: &mut TestAppContext) {
    let alone = Setup {
        shown: Shown::Message,
        ..ALERT
    };
    for skin in SKINS {
        let (cx, _, _) = open_window(cx, skin, alone);
        click_trigger(cx);
        assert!(cx.debug_bounds(SECOND).is_none());
        let surface = bounds(cx, SURFACE);
        let button = bounds(cx, FIRST);
        if skin == Skin::Windows {
            // One button alone takes the right half.
            assert!(button.left() > surface.center().x, "{button:?}");
        } else {
            assert!(button.size.width > surface.size.width * 0.8, "{button:?}");
        }
    }
}

#[gpui::test]
fn buttons_with_long_words_go_above_one_another(cx: &mut TestAppContext) {
    let long = Setup {
        long_words: true,
        ..ALERT
    };
    for skin in [Skin::Mac, Skin::Adwaita] {
        let (cx, _, _) = open_window(cx, skin, long);
        click_trigger(cx);
        // OK, the second in the row, lies above Cancel.
        let (cancel, ok) = (bounds(cx, FIRST), bounds(cx, SECOND));
        assert!(ok.bottom() < cancel.top(), "{skin:?} {ok:?} {cancel:?}");
        assert_eq!(ok.size.width, cancel.size.width, "{skin:?}");
    }
}

#[gpui::test]
fn a_click_beside_closes_only_a_dialog_told_to(cx: &mut TestAppContext) {
    let closable = Setup {
        overlay_closable: true,
        ..DIALOG
    };
    for (setup, closes) in [(DIALOG, false), (ALERT, false), (closable, true)] {
        let (cx, log, _) = open_window(cx, Skin::Mac, setup);
        click_trigger(cx);
        taken(&log);
        cx.simulate_click(point(px(5.), px(500.)), Modifiers::default());
        draw(cx);
        assert_eq!(is_open(cx), !closes);
        assert!(!taken(&log).contains(&"outside".to_owned()));
    }
}

#[gpui::test]
fn the_buttons_of_a_footer_confirm_and_cancel(cx: &mut TestAppContext) {
    let (cx, log, _) = open_window(cx, Skin::Mac, DIALOG);
    click_trigger(cx);
    taken(&log);
    click(cx, SECOND);
    assert!(!is_open(cx));
    assert_eq!(taken(&log), ["yes", "ok", "false Confirm", "close"]);

    click_trigger(cx);
    taken(&log);
    click(cx, FIRST);
    assert!(!is_open(cx));
    assert_eq!(taken(&log), ["cancel", "false Cancel", "close"]);
}

#[gpui::test]
fn tab_stays_in_the_dialog_and_space_presses_the_button(cx: &mut TestAppContext) {
    let (cx, log, _) = open_window(cx, Skin::Adwaita, DIALOG);
    click_trigger(cx);
    taken(&log);
    // Inside, the select, No, Yes, and the close button: and around again.
    for _ in 0..6 {
        press(cx, "tab");
    }
    press(cx, "space");
    assert_eq!(taken(&log), ["inside"]);

    // Past the select to No, which Space presses as a click does.
    press(cx, "tab");
    press(cx, "tab");
    press(cx, "space");
    assert!(!is_open(cx));
    assert_eq!(taken(&log), ["cancel", "false Cancel", "close"]);
}

#[gpui::test]
fn enter_confirms_whatever_button_has_the_focus(cx: &mut TestAppContext) {
    let (cx, log, _) = open_window(cx, Skin::Mac, ALERT);
    click_trigger(cx);
    taken(&log);
    // Cancel.
    press(cx, "tab");
    press(cx, "enter");
    assert_eq!(taken(&log), ["ok", "false Confirm", "close"]);
}

#[gpui::test]
fn an_application_that_holds_whether_it_is_open_gets_the_focus_back(cx: &mut TestAppContext) {
    for opened in [Opened::Application, Opened::DrawnWhileOpen] {
        let setup = Setup { opened, ..ALERT };
        let (cx, log, _) = open_window(cx, Skin::Mac, setup);
        click(cx, "before");
        assert!(is_open(cx));
        taken(&log);
        press(cx, "escape");
        assert!(!is_open(cx));
        taken(&log);
        press(cx, "space");
        assert_eq!(taken(&log), ["before"]);
        assert!(is_open(cx));
    }
}

#[gpui::test]
fn a_dialog_kept_open_keeps_the_focus(cx: &mut TestAppContext) {
    let setup = Setup {
        opened: Opened::Stubborn,
        ..ALERT
    };
    let (cx, log, _) = open_window(cx, Skin::Mac, setup);
    // Opened by the application once, and never closed by it.
    click(cx, "before");
    let view = cx.update(|window, cx| {
        window
            .root::<Root>()
            .flatten()
            .and_then(|root| root.read(cx).view().clone().downcast::<Harness>().ok())
            .unwrap()
    });
    view.update(cx, |harness, cx| {
        harness.open = true;
        cx.notify();
    });
    draw(cx);
    taken(&log);
    press(cx, "escape");
    press(cx, "escape");
    assert!(is_open(cx));
    assert_eq!(
        taken(&log),
        [
            "cancel",
            "false Cancel",
            "close",
            "cancel",
            "false Cancel",
            "close"
        ]
    );
}

#[gpui::test]
fn a_handle_opens_and_closes(cx: &mut TestAppContext) {
    let setup = Setup {
        opened: Opened::Handle,
        ..DIALOG
    };
    let (cx, _, handle) = open_window(cx, Skin::Windows, setup);
    cx.update(|window, cx| handle.open(window, cx));
    draw(cx);
    assert!(is_open(cx));
    press(cx, "escape");
    assert!(!is_open(cx));
    assert!(!handle.is_open());
}

#[gpui::test]
fn only_gnome_draws_a_close_button_by_itself(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, _, _) = open_window(cx, skin, DIALOG);
        click_trigger(cx);
        assert_eq!(
            cx.debug_bounds(CLOSE).is_some(),
            skin == Skin::Adwaita,
            "{skin:?}"
        );
        press(cx, "escape");
    }
    let asked = Setup {
        close_button: Some(true),
        ..DIALOG
    };
    let (cx, log, _) = open_window(cx, Skin::Windows, asked);
    click_trigger(cx);
    taken(&log);
    click(cx, CLOSE);
    assert!(!is_open(cx));
    assert_eq!(taken(&log), ["cancel", "false Cancel", "close"]);
}

#[gpui::test]
fn a_list_opens_over_the_dialog_and_leaves_it_open(cx: &mut TestAppContext) {
    const OPTION: &str = "native-skin-option-1";
    let (cx, log, _) = open_window(cx, Skin::Windows, DIALOG);
    click_trigger(cx);
    taken(&log);
    // Inside, then the select.
    press(cx, "tab");
    press(cx, "tab");
    for key in ["escape", "enter"] {
        press(cx, "space");
        assert!(cx.debug_bounds(OPTION).is_some(), "{key}");
        press(cx, key);
        assert!(cx.debug_bounds(OPTION).is_none(), "{key}");
        assert!(is_open(cx), "{key}");
    }
    press(cx, "space");
    click(cx, OPTION);
    assert!(cx.debug_bounds(OPTION).is_none());
    assert!(is_open(cx));
    assert_eq!(taken(&log), Vec::<String>::new());
}

#[gpui::test]
fn each_skin_gives_a_dialog_its_width_in_the_middle(cx: &mut TestAppContext) {
    for (skin, dialog, alert) in [
        (Skin::Mac, 390., 260.),
        (Skin::Windows, 320., 320.),
        (Skin::Adwaita, 360., 300.),
    ] {
        for (setup, width) in [(DIALOG, dialog), (ALERT, alert)] {
            let (cx, _, _) = open_window(cx, skin, setup);
            click_trigger(cx);
            let surface = bounds(cx, SURFACE);
            assert_eq!(surface.size.width, px(width), "{skin:?} {:?}", setup.shown);
            let viewport = cx.update(|window, _| window.viewport_size());
            let off = surface.center() - point(viewport.width / 2., viewport.height / 2.);
            assert!(off.x.abs() <= px(1.) && off.y.abs() <= px(1.), "{off:?}");
        }
    }
}

#[gpui::test]
fn a_screen_reader_gets_the_role_the_name_and_the_description(cx: &mut TestAppContext) {
    for (setup, role, description) in [
        (DIALOG, Role::Dialog, None),
        (ALERT, Role::AlertDialog, Some("It cannot be brought back.")),
    ] {
        let (cx, _, _) = open_window(cx, Skin::Mac, setup);
        click_trigger(cx);
        let node = cx.update(|window, _| {
            snapshots(window)
                .into_iter()
                .find(|node| node.role() == Some(role))
                .unwrap()
        });
        assert_eq!(node.label(), Some("Delete it?"));
        assert_eq!(node.description(), description);
    }
}

fn palette(dark: bool) -> Palette {
    Palette {
        dark,
        accent: rgb(0x0035_84e4).into(),
        accent_foreground: gpui::white(),
        background: if dark { gpui::black() } else { gpui::white() },
    }
}

#[test]
fn each_skin_has_its_own_shape_and_row_of_buttons() {
    let shapes = SKINS.map(|skin| {
        let dialog = dialog_look(skin, false, palette(false));
        let alert = dialog_look(skin, true, palette(false));
        (
            dialog.radius,
            alert.radius,
            dialog.footer.row,
            alert.footer.row,
            alert.button.map(|button| button.height),
        )
    });
    assert_eq!(
        shapes,
        [
            (26., 26., Row::End, Row::Columns, Some(28.)),
            (8., 8., Row::Halves, Row::Halves, None),
            (15., 18., Row::Columns, Row::Columns, Some(44.)),
        ]
    );
}

#[test]
fn the_window_behind_is_covered_in_light_and_dark() {
    for skin in SKINS {
        for dark in [false, true] {
            for alert in [false, true] {
                let look = dialog_look(skin, alert, palette(dark));
                assert!(
                    look.overlay.a > 0. && look.overlay.a < 1.,
                    "{skin:?} {dark}"
                );
                assert!(look.background.a >= 1., "{skin:?} {dark}");
                assert_ne!(look.foreground, look.background, "{skin:?} {dark}");
            }
        }
    }
}
