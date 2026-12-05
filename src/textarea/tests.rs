//! The field of several lines in a window: its height, wrapping, scrollbar and menu.

use std::cell::Cell;
use std::rc::Rc;

use gpui::base::input::TextareaState;
use gpui::{
    AppContext as _, Background, Context, Entity, Focusable as _, IntoElement, KeyBinding,
    Modifiers, MouseButton, ParentElement as _, Pixels, Point, Render, Styled as _, TestAppContext,
    VisualTestContext, Window, div, point, px,
};

use super::Textarea;
use crate::draw::palette;
use crate::input::FIELD_SELECTOR;
use crate::input::look::input_look;
use crate::menu::commands::{COMMAND_SELECTOR, MENU_SELECTOR};
use crate::scroll::look::{ThumbLook, scrollbar_look};
use crate::{Skin, set_skin};

gpui::actions!(textarea_tests, [NextTab]);

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

struct Harness {
    state: Entity<TextareaState>,
    disabled: bool,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size(px(600.)).child(
            Textarea::new(&self.state)
                .disabled(self.disabled)
                .w(px(200.)),
        )
    }
}

fn open(
    cx: &mut TestAppContext,
    skin: Skin,
    build: fn(TextareaState) -> TextareaState,
    disabled: bool,
) -> (&mut VisualTestContext, Entity<TextareaState>) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
        // The scrollbar appears at once.
        cx.set_reduce_motion(true);
    });
    let (view, cx) = cx.add_window_view(move |window, cx| Harness {
        state: cx.new(|cx| build(TextareaState::new(window, cx))),
        disabled,
    });
    cx.update(|window, _| window.activate_window());
    draw(cx);
    let state = view.read_with(cx, |harness, _| harness.state.clone());
    (cx, state)
}

fn four_rows(state: TextareaState) -> TextareaState {
    state.rows(4)
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

fn focus(cx: &mut VisualTestContext, state: &Entity<TextareaState>) {
    cx.update(|window, cx| state.update(cx, |state, cx| state.focus(window, cx)));
    draw(cx);
}

fn type_text(cx: &mut VisualTestContext, text: &str) {
    cx.simulate_input(text);
    draw(cx);
}

fn keys(cx: &mut VisualTestContext, keys: &str) {
    cx.simulate_keystrokes(keys);
    draw(cx);
}

fn value(cx: &mut VisualTestContext, state: &Entity<TextareaState>) -> String {
    state.read_with(cx, |state, _| state.value().to_string())
}

fn height(cx: &mut VisualTestContext) -> f32 {
    f32::from(cx.debug_bounds(FIELD_SELECTOR).unwrap().size.height)
}

/// How tall a field of `rows` is in the skin.
fn expected_height(cx: &mut VisualTestContext, skin: Skin, rows: f32) -> f32 {
    cx.update(|_, cx| {
        let look = input_look(skin, palette(cx));
        rows * look.line_height() + 2. * look.padding_vertical()
    })
}

fn assert_height(cx: &mut VisualTestContext, skin: Skin, rows: f32) {
    let (actual, expected) = (height(cx), expected_height(cx, skin, rows));
    // Whole device pixels.
    assert!(
        (actual - expected).abs() <= 0.5,
        "{skin:?}: {actual} {expected}"
    );
}

/// The thumbs painted with the color of `thumb`: how thick and long each is. GPUI paints
/// a rounded quad in parts, so each is counted once.
fn thumbs(cx: &mut VisualTestContext, thumb: ThumbLook) -> Vec<(f32, f32)> {
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let mut found: Vec<_> = window
            .painted_quads()
            .iter()
            .filter(|quad| quad.background == Background::from(thumb.color))
            .map(|quad| quad.bounds)
            .collect();
        found.dedup();
        found
            .iter()
            .map(|bounds| {
                let size = bounds.size;
                (size.width.as_f32() / scale, size.height.as_f32() / scale)
            })
            .collect()
    })
}

fn widths(cx: &mut VisualTestContext, thumb: ThumbLook) -> Vec<f32> {
    thumbs(cx, thumb).iter().map(|(width, _)| *width).collect()
}

fn move_to(cx: &mut VisualTestContext, place: Point<Pixels>) {
    cx.simulate_mouse_move(place, None, Modifiers::default());
    draw(cx);
}

#[gpui::test]
fn the_field_is_as_tall_as_its_rows(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Mac, four_rows, false);
    for skin in SKINS {
        cx.update(|window, cx| {
            set_skin(cx, skin);
            window.refresh();
        });
        draw(cx);
        assert_height(cx, skin, 4.);
        let width = cx.debug_bounds(FIELD_SELECTOR).unwrap().size.width;
        assert_eq!(width, px(200.), "{skin:?}");
    }
}

/// One line of it is a field of one line.
#[gpui::test]
fn one_row_is_as_tall_as_an_input(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, _) = open(cx, skin, |state| state.rows(1), false);
        let input = cx.update(|_, cx| input_look(skin, palette(cx)).height);
        let actual = height(cx);
        assert!((actual - input).abs() <= 0.5, "{skin:?}: {actual} {input}");
    }
}

#[gpui::test]
fn enter_starts_a_line_and_the_field_grows(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Windows, |state| state.auto_grow(2, 4), false);
    assert_height(cx, Skin::Windows, 2.);
    focus(cx, &state);
    type_text(cx, "a");
    keys(cx, "enter");
    type_text(cx, "b");
    keys(cx, "enter");
    type_text(cx, "c");
    assert_eq!(value(cx, &state), "a\nb\nc");
    assert_height(cx, Skin::Windows, 3.);
    for _ in 0..4 {
        keys(cx, "enter");
    }
    assert_height(cx, Skin::Windows, 4.);
}

#[gpui::test]
fn a_long_line_wraps(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Adwaita, |state| state.auto_grow(1, 8), false);
    focus(cx, &state);
    let one = height(cx);
    type_text(cx, &"word ".repeat(30));
    assert!(height(cx) > one * 1.5, "{} {one}", height(cx));
}

#[gpui::test]
fn a_longer_text_shows_the_scrollbar_of_the_skin(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, state) = open(cx, skin, four_rows, false);
        let look = cx.update(|_, cx| scrollbar_look(skin, palette(cx)));
        assert!(thumbs(cx, look.rest).is_empty(), "{skin:?}");
        focus(cx, &state);
        for _ in 0..12 {
            keys(cx, "enter");
        }
        assert_eq!(widths(cx, look.rest), [look.rest.width], "{skin:?}");
    }
}

/// A text long enough to make the thumb as short as it gets.
#[gpui::test]
fn the_thumb_is_no_shorter_than_in_the_system(cx: &mut TestAppContext) {
    for skin in SKINS {
        let (cx, state) = open(cx, skin, four_rows, false);
        let look = cx.update(|_, cx| scrollbar_look(skin, palette(cx)));
        focus(cx, &state);
        for _ in 0..40 {
            keys(cx, "enter");
        }
        let length = thumbs(cx, look.rest).first().map(|(_, length)| *length);
        assert!(
            length.is_some_and(|length| (length - look.min_length).abs() <= 0.5),
            "{skin:?}: {length:?}"
        );
    }
}

#[gpui::test]
fn the_thumb_widens_under_the_pointer_and_stays_so(cx: &mut TestAppContext) {
    for skin in [Skin::Windows, Skin::Adwaita] {
        let (cx, state) = open(cx, skin, four_rows, false);
        let look = cx.update(|_, cx| scrollbar_look(skin, palette(cx)));
        focus(cx, &state);
        for _ in 0..12 {
            keys(cx, "enter");
        }
        let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
        // On the thumb, which the caret at the end has taken to the bottom.
        let place = point(
            field.right() - px(look.inset + 1.),
            field.bottom() - px(look.inset + 6.),
        );
        for _ in 0..3 {
            move_to(cx, place);
            assert_eq!(widths(cx, look.hover), [look.hover.width], "{skin:?}");
        }
    }
}

#[gpui::test]
fn a_right_press_opens_the_menu_and_copy_works(cx: &mut TestAppContext) {
    let (cx, state) = open(
        cx,
        Skin::Windows,
        |state| state.default_value("one\ntwo"),
        false,
    );
    cx.update(|window, cx| {
        state.update(cx, |state, cx| {
            state.focus(window, cx);
            state.select_all(window, cx);
        });
    });
    draw(cx);
    let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
    let place = point(field.left() + px(14.), field.top() + px(14.));
    cx.simulate_mouse_down(place, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(place, MouseButton::Right, Modifiers::default());
    draw(cx);
    assert!(cx.debug_bounds(MENU_SELECTOR).is_some());
    let copy: &'static str = Box::leak(format!("{COMMAND_SELECTOR}-1").into_boxed_str());
    let row = cx.debug_bounds(copy).unwrap();
    cx.simulate_click(row.center(), Modifiers::default());
    draw(cx);
    assert_eq!(
        cx.read_from_clipboard().and_then(|item| item.text()),
        Some("one\ntwo".to_owned())
    );
    assert!(cx.update(|window, cx| state.focus_handle(cx).is_focused(window)));
}

/// The padding is the editor's, so unlike a field of one line it opens the menu too.
#[gpui::test]
fn a_right_press_on_the_padding_opens_the_menu(cx: &mut TestAppContext) {
    let (cx, _) = open(cx, Skin::Windows, four_rows, false);
    let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
    let place = point(field.left() + px(2.), field.top() + px(2.));
    cx.simulate_mouse_down(place, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(place, MouseButton::Right, Modifiers::default());
    draw(cx);
    assert!(cx.debug_bounds(MENU_SELECTOR).is_some());
}

#[gpui::test]
fn without_wrapping_a_scrollbar_lies_along_the_bottom(cx: &mut TestAppContext) {
    let (cx, state) = open(
        cx,
        Skin::Mac,
        |state| four_rows(state).soft_wrap(false),
        false,
    );
    let look = cx.update(|_, cx| scrollbar_look(Skin::Mac, palette(cx)));
    focus(cx, &state);
    type_text(cx, &"word ".repeat(20));
    let found = thumbs(cx, look.rest);
    assert_eq!(
        found.iter().map(|(_, height)| *height).collect::<Vec<_>>(),
        [look.rest.width]
    );
}

#[gpui::test]
fn a_disabled_field_takes_nothing(cx: &mut TestAppContext) {
    let (cx, state) = open(cx, Skin::Mac, four_rows, true);
    let field = cx.debug_bounds(FIELD_SELECTOR).unwrap();
    for button in [MouseButton::Left, MouseButton::Right] {
        cx.simulate_mouse_down(field.center(), button, Modifiers::default());
        cx.simulate_mouse_up(field.center(), button, Modifiers::default());
        draw(cx);
    }
    assert!(cx.debug_bounds(MENU_SELECTOR).is_none());
    assert!(!cx.update(|window, cx| state.focus_handle(cx).is_focused(window)));
    type_text(cx, "a");
    assert_eq!(value(cx, &state), "");
}

/// Two fields under each other, the second styled by the test.
struct Pair {
    first: Entity<TextareaState>,
    second: Entity<TextareaState>,
    style: fn(Textarea) -> Textarea,
}

impl Render for Pair {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size(px(600.))
            .child(Textarea::new(&self.first).w(px(200.)))
            .child((self.style)(Textarea::new(&self.second).w(px(200.))))
    }
}

type States = (Entity<TextareaState>, Entity<TextareaState>);

fn open_pair(
    cx: &mut TestAppContext,
    skin: Skin,
    style: fn(Textarea) -> Textarea,
) -> (&mut VisualTestContext, States) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let (view, cx) = cx.add_window_view(move |window, cx| {
        let mut state = || cx.new(|cx| TextareaState::new(window, cx).rows(4));
        Pair {
            first: state(),
            second: state(),
            style,
        }
    });
    cx.update(|window, _| window.activate_window());
    draw(cx);
    let states = view.read_with(cx, |pair, _| (pair.first.clone(), pair.second.clone()));
    (cx, states)
}

fn is_focused(cx: &mut VisualTestContext, state: &Entity<TextareaState>) -> bool {
    cx.update(|window, cx| state.focus_handle(cx).is_focused(window))
}

#[gpui::test]
fn in_windows_tab_leaves_the_field(cx: &mut TestAppContext) {
    let (cx, (first, second)) = open_pair(cx, Skin::Windows, |area| area);
    focus(cx, &first);
    type_text(cx, "a");
    keys(cx, "tab");
    assert!(is_focused(cx, &second));
    assert_eq!(value(cx, &first), "a");
    keys(cx, "shift-tab");
    assert!(is_focused(cx, &first));
}

#[gpui::test]
fn in_macos_and_gnome_tab_indents_and_ctrl_tab_leaves(cx: &mut TestAppContext) {
    for skin in [Skin::Mac, Skin::Adwaita] {
        let (cx, (first, second)) = open_pair(cx, skin, |area| area);
        focus(cx, &first);
        type_text(cx, "a");
        keys(cx, "tab");
        assert!(is_focused(cx, &first), "{skin:?}");
        assert!(value(cx, &first).len() > 1, "{skin:?}");
        keys(cx, "shift-tab");
        assert!(is_focused(cx, &first), "{skin:?}");
        let indented = value(cx, &first);
        keys(cx, "ctrl-tab");
        assert!(is_focused(cx, &second), "{skin:?}");
        keys(cx, "ctrl-shift-tab");
        assert!(is_focused(cx, &first), "{skin:?}");
        assert_eq!(value(cx, &first), indented, "{skin:?}");
    }
}

/// `reference/textarea.md` says so: the application may use Ctrl+Tab, for its tabs say.
#[gpui::test]
fn a_binding_of_the_applications_takes_ctrl_tab(cx: &mut TestAppContext) {
    let (cx, (first, _)) = open_pair(cx, Skin::Adwaita, |area| area);
    let taken = Rc::new(Cell::new(0));
    let count = taken.clone();
    cx.update(|_, cx| {
        cx.bind_keys([KeyBinding::new("ctrl-tab", NextTab, None)]);
        cx.on_action(move |_: &NextTab, _| count.set(count.get() + 1));
    });
    focus(cx, &first);
    keys(cx, "ctrl-tab");
    assert_eq!(taken.get(), 1);
    assert!(is_focused(cx, &first));
}

/// Lines follow the size of the text, so that larger letters don't lie on each other.
#[gpui::test]
fn a_larger_text_makes_taller_lines(cx: &mut TestAppContext) {
    let (cx, (first, second)) = open_pair(cx, Skin::Windows, |area| area.text_size(px(24.)));
    let heights = [first, second]
        .map(|state| state.read_with(cx, |state, _| f32::from(state.line_height().unwrap())));
    // 1.3 of 14 and of 24, in whole pixels.
    assert_eq!(heights, [18., 31.]);
}

#[gpui::test]
fn a_height_of_the_applications_makes_the_editor_taller(cx: &mut TestAppContext) {
    let (cx, (_, second)) = open_pair(cx, Skin::Windows, |area| area.h(px(200.)));
    focus(cx, &second);
    // Ten lines fit in 200 px of the field, and would not in four rows.
    for _ in 0..9 {
        keys(cx, "enter");
    }
    let offset = second.read_with(cx, |state, _| state.scroll_offset());
    assert_eq!(offset.y, px(0.));
}
