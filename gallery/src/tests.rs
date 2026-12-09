//! The choices of the title bar reach the whole application, and the page follows them.

use gpui::base::Root;
use gpui::component::{ActiveTheme as _, ThemeMode};
use gpui::{
    AppContext as _, KeyDownEvent, KeyUpEvent, Keystroke, Modifiers, TestAppContext,
    VisualTestContext, Window, px,
};
use gpui_kit_native_skin::{Skin, set_skin, skin};

use super::accent::{self, Accent};
use super::{Gallery, Page, apply_theme};

fn draw(cx: &mut VisualTestContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx));
    cx.run_until_parked();
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    draw(cx);
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    draw(cx);
}

/// A row of a page has no height of its own: it shrinks and grows with the skin.
#[gpui::test]
fn each_row_is_as_high_as_its_control(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    // The Checkbox page has a column of three with the space between them.
    let controls = [
        (34., 32., 24.),
        (34., 32., 24.),
        (26., 20., 24.),
        (76., 76., 64.),
        // A column of three.
        (76., 84., 60.),
        // Two paths and a button.
        (126., 108., 88.),
        // Three sliders, the first with the value beside it.
        (108., 120., 96.),
        // A bar with the value beside it, a slider and a moving bar.
        (80., 79., 78.),
        // The larger spinner, or the line of text beside it.
        (20., 32., 32.),
        // The high area.
        (100., 100., 100.),
        // Four fields side by side.
        (34., 32., 24.),
        // Four number fields side by side.
        (34., 32., 24.),
        // The field of four lines is the tallest.
        (91., 86., 75.),
        // Toggles side by side.
        (34., 32., 24.),
        // Four groups under one another.
        (172., 164., 132.),
        // Two rows of links; the line of text is the higher on a Mac.
        (80., 76., 52.),
        // Three sections, the first open.
        (259., 249., 132.),
        // Tabs over two check boxes, and tabs alone.
        (152., 192., 136.),
        // The buttons that open the dialogs.
        (34., 32., 24.),
        // Three combo boxes and a select side by side.
        (34., 32., 24.),
        // Buttons with menus, the area with a menu, and a line of text.
        (174., 172., 164.),
        // A group of four rows over one of a row and a slider.
        (456., 522., 388.),
        // A list of 240 over a line of text.
        (272., 272., 272.),
    ];
    for ((page, row), (adwaita, windows, mac)) in [
        (Page::Button, "row-Button"),
        (Page::Select, "row-Select"),
        (Page::Switch, "row-Switch"),
        (Page::Checkbox, "row-Checkbox"),
        (Page::Radio, "row-Radio"),
        (Page::Breadcrumb, "row-Breadcrumb"),
        (Page::Slider, "row-Slider"),
        (Page::Progress, "row-Progress"),
        (Page::Spinner, "row-Spinner"),
        (Page::Tooltip, "row-Tooltip"),
        (Page::Input, "row-Input"),
        (Page::NumberInput, "row-NumberInput"),
        (Page::Textarea, "row-Textarea"),
        (Page::Toggle, "row-Toggle"),
        (Page::ToggleGroup, "row-ToggleGroup"),
        (Page::Link, "row-Link"),
        (Page::Collapsible, "row-Collapsible"),
        (Page::Tabs, "row-Tabs"),
        (Page::Dialog, "row-Dialog"),
        (Page::Combobox, "row-Combobox"),
        (Page::Menu, "row-Menu"),
        (Page::GroupBox, "row-GroupBox"),
        (Page::ListBox, "row-ListBox"),
    ]
    .into_iter()
    .zip(controls)
    {
        gallery.update(cx, |gallery, cx| {
            gallery.page = page;
            cx.notify();
        });
        for (chosen, height) in [
            (Skin::Adwaita, adwaita),
            (Skin::Windows, windows),
            (Skin::Mac, mac),
        ] {
            cx.update(|_, cx| set_skin(cx, chosen));
            // An open section takes a frame to measure its new content.
            draw(cx);
            draw(cx);
            let bounds = cx.debug_bounds(row).unwrap();
            assert_eq!(bounds.size.height, px(height), "{chosen:?} {row}");
        }
    }
}

#[gpui::test]
fn a_folder_of_the_path_cuts_it_off_there(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, Skin::Mac);
    });
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.page = Page::Breadcrumb;
        cx.notify();
    });
    draw(cx);

    // Near the left edge of the path is its first folder.
    let path = cx.debug_bounds("folders").unwrap();
    let first = gpui::point(path.left() + px(10.), path.center().y);
    cx.simulate_click(first, Modifiers::default());
    draw(cx);
    gallery.read_with(cx, |gallery, _| assert_eq!(gallery.depth, 1));
}

#[gpui::test]
fn a_click_in_the_sidebar_shows_that_controls_page(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    draw(cx);
    assert!(cx.debug_bounds("page-Button").is_some());

    let select = cx.debug_bounds("native-skin-sidebar-item-15").unwrap();
    cx.simulate_click(select.center(), Modifiers::default());
    draw(cx);
    gallery.read_with(cx, |gallery, _| assert_eq!(gallery.page, Page::Select));
    assert!(cx.debug_bounds("page-Select").is_some());
    assert!(cx.debug_bounds("row-Button").is_none());
}

/// The sidebar keeps the focus after a click on it, and the menu's actions go from there.
#[gpui::test]
fn the_file_menu_works_after_a_click_in_the_sidebar(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.update(|window, _| window.activate_window());
    draw(cx);
    let menu = cx.debug_bounds("native-skin-sidebar-item-10").unwrap();
    cx.simulate_click(menu.center(), Modifiers::default());
    draw(cx);

    // The File button is the first in the row.
    let row = cx.debug_bounds("row-Menu").unwrap();
    cx.simulate_click(
        row.origin + gpui::point(px(10.), px(10.)),
        Modifiers::default(),
    );
    draw(cx);
    let first = cx.debug_bounds("native-skin-command-0").unwrap();
    cx.simulate_click(first.center(), Modifiers::default());
    draw(cx);
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(gallery.menus.last, "New Window");
    });
}

#[gpui::test]
fn the_title_bars_menu_reaches_the_application(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    cx.update(|window, cx| {
        window.activate_window();
        set_skin(cx, Skin::Windows);
    });
    let click = |cx: &mut VisualTestContext, selector: &'static str| {
        draw(cx);
        let at = cx.debug_bounds(selector).unwrap().center();
        cx.simulate_click(at, Modifiers::default());
        draw(cx);
    };
    click(cx, "native-skin-app-menu-title-0");
    click(cx, "native-skin-command-0");
    gallery.read_with(cx, |gallery, _| {
        assert_eq!(gallery.menus.last, "New Window");
    });

    // View, Theme, Dark.
    click(cx, "native-skin-app-menu-title-2");
    click(cx, "native-skin-command-0");
    click(cx, "native-skin-command-1-1");
    cx.update(|_, cx| assert!(cx.theme().mode.is_dark()));
}

#[gpui::test]
fn the_sidebar_page_has_room_for_its_whole_sample(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let (gallery, cx) = cx.add_window_view(Gallery::new);
    gallery.update(cx, |gallery, cx| {
        gallery.page = Page::Sidebar;
        cx.notify();
    });
    // Three rows of each skin, with the space between them.
    for (chosen, rows) in [
        (Skin::Adwaita, 114.),
        (Skin::Windows, 120.),
        (Skin::Mac, 84.),
    ] {
        cx.update(|_, cx| set_skin(cx, chosen));
        draw(cx);
        let bounds = cx.debug_bounds("sample").unwrap();
        assert!(bounds.size.height >= px(rows), "{chosen:?} {bounds:?}");
    }
}

/// The keys of a dialog work while its field has the focus.
#[gpui::test]
fn enter_and_escape_in_the_field_answer_the_dialog(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, Skin::Mac);
    });
    let mut page = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        let gallery = cx.new(|cx| Gallery::new(window, cx));
        page = Some(gallery.clone());
        Root::new(gallery, window, cx)
    });
    let gallery = page.unwrap();
    gallery.update(cx, |gallery, cx| {
        gallery.page = Page::Dialog;
        cx.notify();
    });
    draw(cx);

    // Near the left edge of the row is the button that opens the first dialog.
    for (key, answer) in [("enter", "renamed"), ("escape", "rename canceled")] {
        let row = cx.debug_bounds("row-Dialog").unwrap();
        let first = gpui::point(row.left() + px(10.), row.center().y);
        cx.simulate_click(first, Modifiers::default());
        draw(cx);
        assert!(cx.debug_bounds("native-skin-dialog-surface").is_some());
        // The field is the first thing Tab reaches.
        press(cx, "tab");
        press(cx, key);
        gallery.read_with(cx, |gallery, _| assert_eq!(gallery.answer, answer));
        assert!(cx.debug_bounds("native-skin-dialog-surface").is_none());
    }
}

/// The title bar's selects are the first two things the keyboard reaches.
#[gpui::test]
fn the_title_bar_chooses_the_platform_and_the_theme(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, Skin::Mac);
    });
    let (_, cx) = cx.add_window_view(|window, cx| {
        apply_theme(ThemeMode::Light, Some(window), cx);
        Gallery::new(window, cx)
    });
    draw(cx);

    cx.update(Window::focus_next);
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    cx.update(|_, cx| assert_eq!(skin(cx), Skin::Windows));

    cx.update(Window::focus_next);
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    cx.update(|_, cx| assert!(cx.theme().mode.is_dark()));
}

#[gpui::test]
fn the_theme_takes_the_systems_accent_in_both_modes(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        apply_theme(ThemeMode::Light, None, cx);
        let own = cx.theme().primary;

        let orange = Accent([0xE9, 0x54, 0x20]);
        accent::set(cx, Some(orange));
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            apply_theme(mode, None, cx);
            assert_eq!(cx.theme().primary, orange.color(), "{mode:?}");
        }

        accent::set(cx, None);
        apply_theme(ThemeMode::Light, None, cx);
        assert_eq!(cx.theme().primary, own);
    });
}

#[gpui::test]
fn the_window_has_the_corners_of_gnome_in_both_modes(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui::init(cx);
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            apply_theme(mode, None, cx);
            assert_eq!(cx.theme().window_radius, px(15.), "{mode:?}");
        }
    });
}

#[test]
fn text_on_the_accent_stays_readable() {
    assert_eq!(Accent([0xE9, 0x54, 0x20]).foreground(), gpui::white());
    assert_eq!(Accent([0xF5, 0xC2, 0x11]).foreground(), gpui::black());
}
