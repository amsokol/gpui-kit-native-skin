//! The choices of the title bar reach the whole application, and the page follows them.

use gpui::component::{ActiveTheme as _, ThemeMode};
use gpui::{KeyDownEvent, KeyUpEvent, Keystroke, TestAppContext, VisualTestContext, Window, px};
use gpui_kit_native_skin::{Skin, set_skin, skin};

use super::accent::{self, Accent};
use super::{Fruit, Gallery, apply_theme};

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

/// A row of the page has no height of its own: it shrinks and grows with the skin.
#[gpui::test]
fn each_row_is_as_high_as_its_control(cx: &mut TestAppContext) {
    cx.update(gpui::init);
    let (_, cx) = cx.add_window_view(|_, _| Gallery {
        clicks: 0,
        fruit: Fruit::Apple,
    });
    for (chosen, height) in [(Skin::Adwaita, 34.), (Skin::Windows, 32.), (Skin::Mac, 22.)] {
        cx.update(|_, cx| set_skin(cx, chosen));
        draw(cx);
        for row in ["row-Button", "row-Select"] {
            let bounds = cx.debug_bounds(row).unwrap();
            assert_eq!(bounds.size.height, px(height), "{chosen:?} {row}");
        }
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
        Gallery {
            clicks: 0,
            fruit: Fruit::Apple,
        }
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

#[test]
fn text_on_the_accent_stays_readable() {
    assert_eq!(Accent([0xE9, 0x54, 0x20]).foreground(), gpui::white());
    assert_eq!(Accent([0xF5, 0xC2, 0x11]).foreground(), gpui::black());
}
