//! A button with its menu in a window: opening it, walking it, its submenu, choosing and
//! leaving.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use gpui::base::Root;
use gpui::{
    AppContext as _, Context, InteractiveElement as _, IntoElement, KeyBinding, KeyDownEvent,
    KeyUpEvent, Keystroke, Modifiers, MouseButton, ParentElement as _, Pixels, Render, Styled as _,
    TestAppContext, VisualTestContext, Window, actions, div, point, px,
};

use super::{BUTTON_SELECTOR, MenuButton};
use crate::menu::items::{PopupMenu, PopupMenuItem};
use crate::menu::rows::{BACK_SELECTOR, COMMAND_SELECTOR, KEYS_SELECTOR, MENU_SELECTOR};
use crate::{Skin, set_skin};

actions!(menu_button_tests, [Save]);

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

/// The lines of the menu of the tests, by their index.
const SAVE: usize = 1;
const HIDDEN: usize = 2;
const CANT: usize = 3;
const MORE: usize = 5;
const LAST: usize = 6;

/// What the application heard of the menu.
type Heard = Rc<RefCell<Vec<&'static str>>>;

struct Harness {
    heard: Heard,
    disabled: bool,
    /// Whether the check is on, which choosing it turns.
    hidden: Rc<RefCell<bool>>,
}

impl Harness {
    fn menu(&self) -> PopupMenu {
        let say = |what: &'static str| {
            let heard = self.heard.clone();
            move |_: &mut Window, _: &mut gpui::App| heard.borrow_mut().push(what)
        };
        let hidden = self.hidden.clone();
        let heard = self.heard.clone();
        PopupMenu::new()
            .header("File")
            .item(PopupMenuItem::new("Save").action(Box::new(Save)))
            .item(
                PopupMenuItem::new("Show Hidden")
                    .checked(*self.hidden.borrow())
                    .on_click(move |_, _| {
                        let on = !*hidden.borrow();
                        *hidden.borrow_mut() = on;
                        heard.borrow_mut().push("hidden");
                    }),
            )
            .item(
                PopupMenuItem::new("Cut")
                    .disabled(true)
                    .on_click(say("cut")),
            )
            .separator()
            .item(
                PopupMenuItem::new("More").submenu(
                    PopupMenu::new()
                        .item(PopupMenuItem::new("A").on_click(say("a")))
                        .item(PopupMenuItem::new("B").on_click(say("b"))),
                ),
            )
            .item(PopupMenuItem::new("Last").on_click(say("last")))
    }
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let heard = self.heard.clone();
        div()
            .size(px(600.))
            .pt(px(40.))
            .pl(px(200.))
            .on_action(move |_: &Save, _, _| heard.borrow_mut().push("save"))
            .child(
                MenuButton::new("file")
                    .label("File")
                    .menu(self.menu())
                    .disabled(self.disabled),
            )
    }
}

fn open(cx: &mut TestAppContext, skin: Skin, disabled: bool) -> (&mut VisualTestContext, Heard) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
        cx.bind_keys([KeyBinding::new("ctrl-s", Save, None)]);
    });
    let heard = Heard::default();
    let harness_heard = heard.clone();
    let (_, cx) = cx.add_window_view(move |_, _| Harness {
        heard: harness_heard,
        disabled,
        hidden: Rc::default(),
    });
    cx.update(|window, _| window.activate_window());
    draw(cx);
    (cx, heard)
}

/// Draws a few times: a menu measures what it opens from and its rows.
fn draw(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn selector(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

fn row(index: usize) -> &'static str {
    selector(format!("{COMMAND_SELECTOR}-{index}"))
}

fn sub_row(index: usize) -> &'static str {
    selector(format!("{COMMAND_SELECTOR}-1-{index}"))
}

fn shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn is_open(cx: &mut VisualTestContext) -> bool {
    shown(cx, MENU_SELECTOR)
}

fn submenu_is_open(cx: &mut VisualTestContext) -> bool {
    shown(cx, sub_row(0))
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    draw(cx);
}

fn hover(cx: &mut VisualTestContext, selector: &'static str) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_mouse_move(bounds.center(), None::<MouseButton>, Modifiers::default());
    draw(cx);
}

fn wait(cx: &mut VisualTestContext, millis: u64) {
    cx.executor().advance_clock(Duration::from_millis(millis));
    cx.run_until_parked();
    draw(cx);
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    draw(cx);
}

/// A key pressed and let go, which a button takes as a click.
fn tap(cx: &mut VisualTestContext, key: &'static str) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    draw(cx);
}

/// Whether two places are the same but for the rounding of the menu's.
fn near(first: Pixels, second: Pixels) -> bool {
    (first - second).abs() <= px(1.)
}

/// Gives the button the focus, as Tab would.
fn focus(cx: &mut VisualTestContext) {
    cx.update(Window::focus_next);
    draw(cx);
}

#[gpui::test]
fn a_press_opens_and_closes_the_menu(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, _) = open(cx, skin, false);
        assert!(!is_open(cx), "{skin:?}");
        click(cx, BUTTON_SELECTOR);
        assert!(is_open(cx), "{skin:?}");
        click(cx, BUTTON_SELECTOR);
        assert!(!is_open(cx), "{skin:?}");
    }
}

#[gpui::test]
fn the_menu_opens_below_the_button(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, _) = open(cx, skin, false);
        click(cx, BUTTON_SELECTOR);
        let button = cx.debug_bounds(BUTTON_SELECTOR).unwrap();
        let menu = cx.debug_bounds(MENU_SELECTOR).unwrap();
        if skin == Skin::Adwaita {
            // Centered on it, past its arrow.
            assert!(near(menu.top(), button.bottom() + px(12.)), "{skin:?}");
            assert!(near(menu.center().x, button.center().x), "{skin:?}");
        } else {
            assert!(near(menu.top(), button.bottom() + px(4.)), "{skin:?}");
            assert!(near(menu.left(), button.left()), "{skin:?}");
        }
    }
}

#[gpui::test]
fn a_click_on_a_command_does_it_and_closes(cx: &mut TestAppContext) {
    let (cx, heard) = open(cx, Skin::Windows, false);
    for index in [SAVE, LAST] {
        click(cx, BUTTON_SELECTOR);
        click(cx, row(index));
        assert!(!is_open(cx), "{index}");
    }
    assert_eq!(*heard.borrow(), ["save", "last"]);
}

#[gpui::test]
fn a_command_that_cant_be_done_stays(cx: &mut TestAppContext) {
    let (cx, heard) = open(cx, Skin::Mac, false);
    click(cx, BUTTON_SELECTOR);
    click(cx, row(CANT));
    assert!(is_open(cx));
    assert!(heard.borrow().is_empty());
}

#[gpui::test]
fn the_keys_open_with_the_first_command_highlighted(cx: &mut TestAppContext) {
    for skin in SKINS {
        for key in ["enter", "space", "down"] {
            let (cx, heard) = open(cx, skin, false);
            focus(cx);
            tap(cx, key);
            assert!(is_open(cx), "{skin:?} {key}");
            // The header is no stop, so the first is Save.
            tap(cx, "enter");
            assert!(!is_open(cx), "{skin:?} {key}");
            assert_eq!(*heard.borrow(), ["save"], "{skin:?} {key}");
            // The focus is back on the button, which Enter opens again.
            tap(cx, "enter");
            assert!(is_open(cx), "{skin:?} {key}");
        }
    }
}

#[gpui::test]
fn the_keys_walk_over_what_cant_be_done(cx: &mut TestAppContext) {
    let (cx, heard) = open(cx, Skin::Adwaita, false);
    focus(cx);
    press(cx, "down end enter");
    press(cx, "down down down down enter");
    // Save, Show Hidden, then More past Cut and the line, then Last.
    assert_eq!(*heard.borrow(), ["last", "last"]);
}

#[gpui::test]
fn a_check_tells_the_application_and_closes(cx: &mut TestAppContext) {
    let (cx, heard) = open(cx, Skin::Windows, false);
    click(cx, BUTTON_SELECTOR);
    click(cx, row(HIDDEN));
    assert!(!is_open(cx));
    assert_eq!(*heard.borrow(), ["hidden"]);
}

#[gpui::test]
fn a_submenu_opens_beside_the_menu_by_the_keys(cx: &mut TestAppContext) {
    for skin in [Skin::Mac, Skin::Windows] {
        let (cx, heard) = open(cx, skin, false);
        focus(cx);
        // Save, Show Hidden, More.
        press(cx, "down down down right");
        assert!(submenu_is_open(cx), "{skin:?}");
        let more = cx.debug_bounds(row(MORE)).unwrap();
        let first = cx.debug_bounds(sub_row(0)).unwrap();
        assert!(first.left() > more.right() - px(10.), "{skin:?}");
        assert!(near(first.top(), more.top()), "{skin:?}");
        press(cx, "left");
        assert!(!submenu_is_open(cx), "{skin:?}");
        assert!(is_open(cx), "{skin:?}");
        press(cx, "right down enter");
        assert!(!is_open(cx), "{skin:?}");
        assert_eq!(*heard.borrow(), ["b"], "{skin:?}");
    }
}

#[gpui::test]
fn escape_leaves_a_submenu_alone_in_windows(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, _) = open(cx, skin, false);
        focus(cx);
        press(cx, "down down down right escape");
        assert_eq!(is_open(cx), skin == Skin::Windows, "{skin:?}");
        assert!(!submenu_is_open(cx), "{skin:?}");
    }
}

#[gpui::test]
fn a_submenu_of_gnome_takes_the_menus_place(cx: &mut TestAppContext) {
    let (cx, heard) = open(cx, Skin::Adwaita, false);
    click(cx, BUTTON_SELECTOR);
    click(cx, row(MORE));
    assert!(submenu_is_open(cx));
    assert!(!shown(cx, row(LAST)), "the menu's lines are gone");
    assert!(shown(cx, BACK_SELECTOR));
    click(cx, BACK_SELECTOR);
    assert!(!submenu_is_open(cx));
    assert!(shown(cx, row(LAST)));
    press(cx, "escape");

    focus(cx);
    press(cx, "down down down right");
    assert!(submenu_is_open(cx));
    // The row that goes back has the highlight; Left on it returns.
    press(cx, "left");
    assert!(shown(cx, row(LAST)));
    press(cx, "right down down enter");
    assert_eq!(*heard.borrow(), ["b"]);
}

#[gpui::test]
fn the_pointer_opens_a_submenu_after_resting_in_windows(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Windows, false);
    click(cx, BUTTON_SELECTOR);
    hover(cx, row(MORE));
    wait(cx, 399);
    assert!(!submenu_is_open(cx));
    wait(cx, 2);
    assert!(submenu_is_open(cx));
    // Onto another row: it closes after the same while.
    hover(cx, row(LAST));
    assert!(submenu_is_open(cx));
    wait(cx, 401);
    assert!(!submenu_is_open(cx));
}

#[gpui::test]
fn the_pointer_opens_a_submenu_at_once_on_the_mac(cx: &mut TestAppContext) {
    let (cx, heard) = open(cx, Skin::Mac, false);
    click(cx, BUTTON_SELECTOR);
    hover(cx, row(MORE));
    assert!(submenu_is_open(cx));
    // Over another row on the way to the submenu: reaching it keeps it open.
    hover(cx, row(LAST));
    wait(cx, 100);
    hover(cx, sub_row(1));
    wait(cx, 400);
    assert!(submenu_is_open(cx));
    // Staying on another row closes it, after a while.
    hover(cx, row(LAST));
    wait(cx, 299);
    assert!(submenu_is_open(cx));
    wait(cx, 2);
    assert!(!submenu_is_open(cx));
    hover(cx, row(MORE));
    click(cx, sub_row(1));
    assert_eq!(*heard.borrow(), ["b"]);
    assert!(!is_open(cx));
}

#[gpui::test]
fn the_pointer_alone_opens_no_submenu_in_gnome(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Adwaita, false);
    click(cx, BUTTON_SELECTOR);
    hover(cx, row(MORE));
    wait(cx, 1000);
    assert!(!submenu_is_open(cx));
}

#[gpui::test]
fn tab_and_a_press_elsewhere_close_the_menu(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, _) = open(cx, skin, false);
        focus(cx);
        press(cx, "down tab");
        assert!(!is_open(cx), "{skin:?}");
        click(cx, BUTTON_SELECTOR);
        cx.simulate_click(point(px(20.), px(500.)), Modifiers::default());
        draw(cx);
        assert!(!is_open(cx), "{skin:?}");
    }
}

#[gpui::test]
fn a_disabled_button_opens_nothing(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Adwaita, true);
    click(cx, BUTTON_SELECTOR);
    assert!(!is_open(cx));
}

#[gpui::test]
fn the_keys_bound_to_a_command_are_written_beside_it(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Windows, false);
    click(cx, BUTTON_SELECTOR);
    let keys = |index| selector(format!("{KEYS_SELECTOR}-{index}"));
    assert!(shown(cx, keys(SAVE)));
    assert!(!shown(cx, keys(LAST)), "it has no action");
}

#[gpui::test]
fn a_button_disabled_while_open_closes_its_menu(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Windows, false);
    focus(cx);
    let before = cx.update(|window, cx| window.focused(cx));
    click(cx, BUTTON_SELECTOR);
    assert!(is_open(cx));
    let harness = cx.update(|window, _| window.root::<Harness>().flatten().unwrap());
    for disabled in [true, false] {
        harness.update(cx, |harness, cx| {
            harness.disabled = disabled;
            cx.notify();
        });
        draw(cx);
        assert!(!is_open(cx), "disabled: {disabled}");
        let after = cx.update(|window, cx| window.focused(cx));
        assert_eq!(after, before, "disabled: {disabled}");
    }
}

/// A dialog with a button that has a menu longer than the dialog.
struct InDialog {
    heard: Heard,
}

impl Render for InDialog {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut menu = PopupMenu::new();
        for _ in 0..10 {
            let heard = self.heard.clone();
            menu = menu.item(
                PopupMenuItem::new("Row").on_click(move |_, _| heard.borrow_mut().push("row")),
            );
        }
        crate::Dialog::new("dialog")
            .open(true)
            .overlay_closable(true)
            .child(MenuButton::new("inside").label("Menu").menu(menu))
    }
}

#[gpui::test]
fn a_menu_in_a_dialog_leaves_the_dialog_open(cx: &mut TestAppContext) {
    const SURFACE: &str = "native-skin-dialog-surface";
    for skin in SKINS {
        cx.update(|cx| {
            gpui::init(cx);
            set_skin(cx, skin);
        });
        let heard = Heard::default();
        let harness_heard = heard.clone();
        let (_, cx) = cx.add_window_view(move |window, cx| {
            let view = cx.new(|_| InDialog {
                heard: harness_heard,
            });
            Root::new(view, window, cx)
        });
        cx.update(|window, _| window.activate_window());
        wait(cx, 400);
        click(cx, BUTTON_SELECTOR);
        wait(cx, 400);
        assert!(is_open(cx), "{skin:?}");
        // The last row, which reaches past the dialog.
        click(cx, row(9));
        assert_eq!(*heard.borrow(), ["row"], "{skin:?}");
        assert!(!is_open(cx), "{skin:?}");
        assert!(shown(cx, SURFACE), "{skin:?}");
        // Escape closes the menu and leaves the dialog.
        click(cx, BUTTON_SELECTOR);
        press(cx, "escape");
        wait(cx, 400);
        assert!(!is_open(cx), "{skin:?}");
        assert!(shown(cx, SURFACE), "{skin:?}");
    }
}
