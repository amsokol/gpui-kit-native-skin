//! The application's menu in a window: the bar of Windows with the pointer and the keys,
//! the button of GNOME, and which commands can be chosen.

use std::cell::RefCell;
use std::rc::Rc;

use gpui::{
    Context, FocusHandle, InteractiveElement as _, IntoElement, KeyBinding, Menu, MenuItem,
    Modifiers, MouseButton, ParentElement as _, Pixels, Render, Styled as _, TestAppContext,
    VisualTestContext, Window, actions, div, px,
};

use super::{AppMenuBar, BUTTON_SELECTOR, TITLE_SELECTOR, neighbor};
use crate::draw::FOCUS_RING_SELECTOR;
use crate::menu::rows::{BACK_SELECTOR, COMMAND_SELECTOR, MENU_SELECTOR};
use crate::{Dialog, Skin, set_skin};

actions!(app_menu_tests, [New, Nobody, Quit, Paste, Light, Taken]);

/// The names of the bar, and the lines of the File menu.
const FILE: usize = 0;
const EDIT: usize = 1;
const VIEW: usize = 2;
const NEW: usize = 0;
const NOBODY: usize = 1;
const QUIT: usize = 2;

type Heard = Rc<RefCell<Vec<&'static str>>>;

/// A window with a field that alone handles Paste, under the menu.
struct Harness {
    field: FocusHandle,
    heard: Heard,
    /// A dialog beside them, if drawn at all, and whether it is open.
    dialog: Option<bool>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let (new, paste, light) = (self.heard.clone(), self.heard.clone(), self.heard.clone());
        div()
            .size(px(600.))
            .on_action(move |_: &New, _, _| new.borrow_mut().push("new"))
            .on_action(move |_: &Light, _, _| light.borrow_mut().push("light"))
            .on_action(|_: &Taken, _, _| {})
            .child(AppMenuBar::new("app-menu"))
            .children(self.dialog.map(|open| Dialog::new("dialog").open(open)))
            .child(
                div()
                    .id("field")
                    .track_focus(&self.field)
                    .size(px(100.))
                    .on_action(move |_: &Paste, _, _| paste.borrow_mut().push("paste")),
            )
    }
}

fn open(cx: &mut TestAppContext, skin: Skin) -> (&mut VisualTestContext, Heard, FocusHandle) {
    let heard = Heard::default();
    let quit = heard.clone();
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
        cx.on_action(move |_: &Quit, _| quit.borrow_mut().push("quit"));
        cx.set_menus([
            Menu::new("File").items([
                MenuItem::action("New", New),
                MenuItem::action("Nobody", Nobody),
                MenuItem::action("Quit", Quit),
            ]),
            Menu::new("Edit").items([MenuItem::action("Paste", Paste)]),
            Menu::new("View").items([MenuItem::submenu(
                Menu::new("Theme").items([MenuItem::action("Light", Light)]),
            )]),
        ]);
    });
    let harness_heard = heard.clone();
    let (harness, cx) = cx.add_window_view(move |_, cx| Harness {
        field: cx.focus_handle(),
        heard: harness_heard,
        dialog: None,
    });
    let field = harness.read_with(cx, |harness, _| harness.field.clone());
    cx.update(|window, cx| {
        window.activate_window();
        field.focus(window, cx);
    });
    draw(cx);
    (cx, heard, field)
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn selector(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

fn name(index: usize) -> &'static str {
    selector(format!("{TITLE_SELECTOR}-{index}"))
}

fn row(index: usize) -> &'static str {
    selector(format!("{COMMAND_SELECTOR}-{index}"))
}

fn shown(cx: &mut VisualTestContext, selector: &'static str) -> bool {
    cx.debug_bounds(selector).is_some()
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx.debug_bounds(selector).unwrap().center();
    cx.simulate_click(at, Modifiers::default());
    draw(cx);
}

fn hover(cx: &mut VisualTestContext, selector: &'static str) {
    let at = cx.debug_bounds(selector).unwrap().center();
    cx.simulate_mouse_move(at, None::<MouseButton>, Modifiers::default());
    draw(cx);
}

fn press(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    draw(cx);
}

/// Alt pressed and let go, with nothing in between.
fn alt(cx: &mut VisualTestContext) {
    let held = Modifiers {
        alt: true,
        ..Modifiers::default()
    };
    cx.simulate_modifiers_change(held);
    cx.simulate_modifiers_change(Modifiers::default());
    draw(cx);
}

/// The name whose menu is open, by where the menu is.
fn open_menu(cx: &mut VisualTestContext) -> Option<usize> {
    let menu = cx.debug_bounds(MENU_SELECTOR)?;
    let near = |first: Pixels, second: Pixels| (first - second).abs() <= px(1.);
    [FILE, EDIT, VIEW].into_iter().find(|index| {
        cx.debug_bounds(name(*index))
            .is_some_and(|title| near(title.left(), menu.left()))
    })
}

fn focused(cx: &mut VisualTestContext) -> Option<FocusHandle> {
    cx.update(|window, cx| window.focused(cx))
}

#[test]
fn the_neighbors_go_round_and_pass_what_cant_open() {
    let open = [true, false, true];
    assert_eq!(neighbor(&open, 0, true), Some(2));
    assert_eq!(neighbor(&open, 2, true), Some(0));
    assert_eq!(neighbor(&open, 0, false), Some(2));
    assert_eq!(neighbor(&[true], 0, true), None);
    assert_eq!(neighbor(&[false], 0, true), None);
    assert_eq!(neighbor(&[], 0, false), None);
}

#[gpui::test]
fn the_mac_skin_draws_nothing(cx: &mut TestAppContext) {
    let (cx, _, field) = open(cx, Skin::Mac);
    assert!(!shown(cx, name(FILE)));
    assert!(!shown(cx, BUTTON_SELECTOR));
    press(cx, "f10");
    alt(cx);
    assert!(!shown(cx, MENU_SELECTOR));
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn a_press_opens_a_menu_and_a_command_goes_where_the_focus_was(cx: &mut TestAppContext) {
    let (cx, heard, field) = open(cx, Skin::Windows);
    click(cx, name(FILE));
    assert_eq!(open_menu(cx), Some(FILE));
    click(cx, name(FILE));
    assert_eq!(open_menu(cx), None);
    click(cx, name(FILE));
    click(cx, row(NEW));
    assert_eq!(open_menu(cx), None);
    click(cx, name(EDIT));
    click(cx, row(0));
    assert_eq!(*heard.borrow(), ["new", "paste"]);
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn a_command_that_nothing_would_do_cant_be_chosen(cx: &mut TestAppContext) {
    let (cx, heard, _) = open(cx, Skin::Windows);
    click(cx, name(FILE));
    click(cx, row(NOBODY));
    assert_eq!(open_menu(cx), Some(FILE));
    assert!(heard.borrow().is_empty());
    // One handled by the application as a whole can.
    click(cx, row(QUIT));
    assert_eq!(*heard.borrow(), ["quit"]);

    // Paste is the field's: with the focus nowhere, nobody has it.
    cx.update(Window::blur);
    draw(cx);
    click(cx, name(EDIT));
    click(cx, row(0));
    assert_eq!(open_menu(cx), Some(EDIT));
    assert_eq!(*heard.borrow(), ["quit"]);
}

#[gpui::test]
fn the_pointer_moves_an_open_menu_along_the_bar(cx: &mut TestAppContext) {
    let (cx, heard, field) = open(cx, Skin::Windows);
    hover(cx, name(EDIT));
    assert_eq!(open_menu(cx), None, "nothing is open yet");
    click(cx, name(FILE));
    hover(cx, name(EDIT));
    assert_eq!(open_menu(cx), Some(EDIT));
    click(cx, row(0));
    assert_eq!(*heard.borrow(), ["paste"]);
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn left_and_right_go_to_the_neighbor_and_into_submenus(cx: &mut TestAppContext) {
    let (cx, heard, field) = open(cx, Skin::Windows);
    click(cx, name(FILE));
    press(cx, "right");
    assert_eq!(open_menu(cx), Some(EDIT));
    press(cx, "right");
    assert_eq!(open_menu(cx), Some(VIEW));
    // The highlight is on the submenu: Right goes into it, Left out of it.
    press(cx, "right");
    assert!(shown(cx, selector(format!("{MENU_SELECTOR}-1"))));
    press(cx, "left");
    assert!(!shown(cx, selector(format!("{MENU_SELECTOR}-1"))));
    assert_eq!(open_menu(cx), Some(VIEW));
    press(cx, "right right");
    assert_eq!(open_menu(cx), Some(FILE), "past a command, round the end");
    press(cx, "left");
    assert_eq!(open_menu(cx), Some(VIEW));
    press(cx, "right enter");
    assert_eq!(*heard.borrow(), ["light"]);
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn alt_and_f10_go_to_the_bar_and_escape_comes_back(cx: &mut TestAppContext) {
    for key in ["alt", "f10"] {
        let (cx, heard, field) = open(cx, Skin::Windows);
        let toggle = |cx: &mut VisualTestContext| {
            if key == "alt" {
                alt(cx);
            } else {
                press(cx, key);
            }
        };
        toggle(cx);
        assert!(shown(cx, FOCUS_RING_SELECTOR), "{key}");
        assert_ne!(focused(cx), Some(field.clone()), "{key}");
        toggle(cx);
        assert_eq!(focused(cx), Some(field.clone()), "{key}");

        toggle(cx);
        press(cx, "right down");
        assert_eq!(open_menu(cx), Some(EDIT), "{key}");
        // Escape closes the menu onto its name, and again leaves the bar.
        press(cx, "escape");
        assert_eq!(open_menu(cx), None, "{key}");
        assert!(shown(cx, FOCUS_RING_SELECTOR), "{key}");
        press(cx, "left enter");
        assert_eq!(open_menu(cx), Some(FILE), "{key}");
        press(cx, "escape escape");
        assert_eq!(focused(cx), Some(field.clone()), "{key}");

        // Opened by the keyboard, the first command is highlighted.
        toggle(cx);
        press(cx, "down enter");
        assert_eq!(*heard.borrow(), ["new"], "{key}");
        assert_eq!(focused(cx), Some(field.clone()), "{key}");

        // The key closes an open menu too.
        toggle(cx);
        press(cx, "down");
        toggle(cx);
        assert_eq!(open_menu(cx), None, "{key}");
        assert_eq!(focused(cx), Some(field), "{key}");
    }
}

#[gpui::test]
fn escape_after_a_press_gives_the_focus_back(cx: &mut TestAppContext) {
    let (cx, _, field) = open(cx, Skin::Windows);
    click(cx, name(FILE));
    press(cx, "escape");
    assert_eq!(open_menu(cx), None);
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn a_press_elsewhere_takes_the_keyboard_off_the_bar(cx: &mut TestAppContext) {
    let (cx, _, field) = open(cx, Skin::Windows);
    press(cx, "f10");
    assert!(shown(cx, FOCUS_RING_SELECTOR));
    // Nothing there takes the focus itself.
    cx.simulate_click(gpui::point(px(400.), px(400.)), Modifiers::default());
    draw(cx);
    assert!(!shown(cx, FOCUS_RING_SELECTOR));
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn the_application_keeps_the_keys_it_takes(cx: &mut TestAppContext) {
    let (cx, _, field) = open(cx, Skin::Windows);
    cx.update(|_, cx| cx.bind_keys([KeyBinding::new("f10", Taken, None)]));
    press(cx, "f10");
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn alt_with_a_click_is_not_the_menus_key(cx: &mut TestAppContext) {
    let (cx, _, field) = open(cx, Skin::Windows);
    let held = Modifiers {
        alt: true,
        ..Modifiers::default()
    };
    cx.simulate_modifiers_change(held);
    cx.simulate_click(gpui::point(px(50.), px(90.)), held);
    cx.simulate_modifiers_change(Modifiers::default());
    draw(cx);
    assert!(!shown(cx, FOCUS_RING_SELECTOR));
    assert_eq!(focused(cx), Some(field));
    alt(cx);
    assert!(shown(cx, FOCUS_RING_SELECTOR), "the next Alt is");
}

#[gpui::test]
fn gnome_has_a_button_with_every_menu_in_it(cx: &mut TestAppContext) {
    let (cx, heard, field) = open(cx, Skin::Adwaita);
    assert!(!shown(cx, name(FILE)));
    click(cx, BUTTON_SELECTOR);
    assert!(shown(cx, MENU_SELECTOR));
    // File, Edit and View.
    assert!(shown(cx, row(VIEW)));
    click(cx, row(EDIT));
    assert!(shown(cx, BACK_SELECTOR));
    click(cx, BACK_SELECTOR);
    click(cx, row(EDIT));
    // The submenu's line, which took the menu's place.
    click(cx, selector(format!("{COMMAND_SELECTOR}-1-0")));
    assert_eq!(*heard.borrow(), ["paste"]);
    assert!(!shown(cx, MENU_SELECTOR));
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn f10_opens_gnomes_menu_and_alt_does_not(cx: &mut TestAppContext) {
    let (cx, heard, field) = open(cx, Skin::Adwaita);
    alt(cx);
    assert!(!shown(cx, MENU_SELECTOR));
    press(cx, "f10");
    assert!(shown(cx, MENU_SELECTOR));
    press(cx, "f10");
    assert!(!shown(cx, MENU_SELECTOR));
    // File, past the row that goes back, to its first command.
    press(cx, "f10 right down enter");
    assert_eq!(*heard.borrow(), ["new"]);
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn an_application_without_menus_shows_nothing(cx: &mut TestAppContext) {
    for skin in [Skin::Windows, Skin::Adwaita] {
        let (cx, _, _) = open(cx, skin);
        cx.update(|_, cx| {
            cx.set_menus(Vec::<Menu>::new());
            cx.refresh_windows();
        });
        draw(cx);
        assert!(!shown(cx, name(FILE)), "{skin:?}");
        assert!(!shown(cx, BUTTON_SELECTOR), "{skin:?}");
    }
}

#[gpui::test]
fn left_and_right_leave_the_only_menu_as_it_is(cx: &mut TestAppContext) {
    let (cx, heard, _) = open(cx, Skin::Windows);
    cx.update(|_, cx| {
        cx.set_menus([
            Menu::new("File").items([MenuItem::action("New", New), MenuItem::action("Quit", Quit)])
        ]);
        cx.refresh_windows();
    });
    draw(cx);
    click(cx, name(FILE));
    // The highlight stays on Quit, not back at the first command.
    press(cx, "down down right left enter");
    assert_eq!(*heard.borrow(), ["quit"]);
}

#[gpui::test]
fn the_bar_does_not_keep_a_focus_of_its_own(cx: &mut TestAppContext) {
    let (cx, heard, _) = open(cx, Skin::Windows);
    cx.update(Window::blur);
    draw(cx);
    click(cx, name(FILE));
    click(cx, row(NEW));
    assert_eq!(*heard.borrow(), ["new"]);
    press(cx, "f10");
    press(cx, "escape");
    assert_eq!(focused(cx), None);
}

#[gpui::test]
fn another_window_takes_the_keyboard_off_the_bar(cx: &mut TestAppContext) {
    let (cx, _, field) = open(cx, Skin::Windows);
    press(cx, "f10");
    assert!(shown(cx, FOCUS_RING_SELECTOR));
    cx.deactivate_window();
    draw(cx);
    assert!(!shown(cx, FOCUS_RING_SELECTOR));
    assert_eq!(focused(cx), Some(field));
}

#[gpui::test]
fn alt_and_f10_do_nothing_under_a_dialog(cx: &mut TestAppContext) {
    // Closed by the application, which draws it closed or not at all.
    for (skin, closed) in [(Skin::Windows, Some(false)), (Skin::Adwaita, None)] {
        let (cx, _, _) = open(cx, skin);
        let harness = cx
            .update(|window, _| window.root::<Harness>().flatten())
            .unwrap();
        let set = |cx: &mut VisualTestContext, dialog| {
            harness.update(cx, |harness, cx| {
                harness.dialog = dialog;
                cx.notify();
            });
            draw(cx);
        };
        set(cx, Some(true));
        let inside = focused(cx);
        press(cx, "f10");
        alt(cx);
        assert_eq!(focused(cx), inside, "{skin:?}");
        assert!(!shown(cx, MENU_SELECTOR), "{skin:?}");
        // The dialog keeps the pointer off the menu too.
        let opens = if skin == Skin::Windows {
            name(FILE)
        } else {
            BUTTON_SELECTOR
        };
        click(cx, opens);
        assert!(!shown(cx, MENU_SELECTOR), "{skin:?}");

        set(cx, closed);
        press(cx, "f10");
        if skin == Skin::Windows {
            assert!(shown(cx, FOCUS_RING_SELECTOR), "{skin:?}");
        } else {
            assert!(shown(cx, MENU_SELECTOR), "{skin:?}");
        }
    }
}
