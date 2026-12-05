//! Progress bars in a window: what is filled, and what moves.

use std::time::Duration;

use gpui::base::LayoutDirection;
use gpui::{
    Background, Bounds, Context, IntoElement, ParentElement as _, Pixels, Render, ScaledPixels,
    Styled as _, TestAppContext, VisualTestContext, Window, div, linear_color_stop,
    linear_gradient, px,
};

use super::look::progress_look;
use super::{BAR_SELECTORS, CONTROL_SELECTOR, Progress, TRACK_SELECTOR};
use crate::draw::palette;
use crate::{Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];
const WIDTH: f32 = 200.;
const FIRST: &str = BAR_SELECTORS[0];
const SECOND: &str = BAR_SELECTORS[1];

struct Harness {
    value: f32,
    indeterminate: bool,
    width: f32,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size(px(400.)).p(px(20.)).flex().items_start().child(
            Progress::new("download")
                .value(self.value)
                .indeterminate(self.indeterminate)
                .w(px(self.width)),
        )
    }
}

fn open_window(
    cx: &mut TestAppContext,
    skin: Skin,
) -> (gpui::Entity<Harness>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
        LayoutDirection::Ltr.set_global(cx);
    });
    let (view, cx) = cx.add_window_view(|_, _| Harness {
        value: 40.,
        indeterminate: false,
        width: WIDTH,
    });
    draw(cx);
    (view, cx)
}

fn change(
    view: &gpui::Entity<Harness>,
    cx: &mut VisualTestContext,
    update: impl FnOnce(&mut Harness),
) {
    view.update(cx, |harness, cx| {
        update(harness);
        cx.notify();
    });
    draw(cx);
}

fn draw(cx: &mut VisualTestContext) {
    for _ in 0..2 {
        cx.update(|window, cx| window.draw(cx).clear(cx));
        cx.run_until_parked();
    }
}

/// Lets `time` pass and draws what the window shows then.
fn pass(view: &gpui::Entity<Harness>, cx: &mut VisualTestContext, time: Duration) {
    cx.executor().advance_clock(time);
    change(view, cx, |_| {});
}

fn bounds(cx: &mut VisualTestContext, selector: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(selector).unwrap()
}

/// Where a bar starts and how wide it is, from the start of the control, in pixels.
fn span(cx: &mut VisualTestContext, selector: &'static str) -> (f32, f32) {
    let control = bounds(cx, CONTROL_SELECTOR);
    let bar = bounds(cx, selector);
    (
        f32::from(bar.left() - control.left()),
        f32::from(bar.size.width),
    )
}

fn assert_span(cx: &mut VisualTestContext, selector: &'static str, start: f32, width: f32) {
    let found = span(cx, selector);
    // Layout rounds to whole pixels of the screen.
    assert!(
        (found.0 - start).abs() <= 1. && (found.1 - width).abs() <= 1.,
        "{selector}: {found:?}, not ({start}, {width})"
    );
}

#[gpui::test]
fn the_value_fills_its_share_and_stays_in_the_range(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Mac);
    for (value, width) in [
        (40., 80.),
        (0., 0.),
        (100., 200.),
        (150., 200.),
        (-5., 0.),
        (f32::INFINITY, 200.),
        (f32::NAN, 0.),
    ] {
        change(&view, cx, |harness| harness.value = value);
        assert_span(cx, FIRST, 0., width);
    }
}

#[gpui::test]
fn each_skin_has_its_own_heights(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Mac);
    for (skin, height, track) in [
        (Skin::Mac, 10., 10.),
        (Skin::Windows, 3., 1.),
        (Skin::Adwaita, 8., 8.),
    ] {
        cx.update(|_, cx| set_skin(cx, skin));
        change(&view, cx, |_| {});
        let control = bounds(cx, CONTROL_SELECTOR);
        let rail = bounds(cx, TRACK_SELECTOR);
        assert_eq!(control.size.height, px(height), "{skin:?}");
        assert_eq!(bounds(cx, FIRST).size.height, px(height), "{skin:?}");
        assert_eq!(rail.size.height, px(track), "{skin:?}");
        assert_eq!(rail.size.width, px(WIDTH), "{skin:?}");
        assert_eq!(rail.center().y, control.center().y, "{skin:?}");
    }
}

/// The background painted over exactly the bounds of the element found by `selector`.
fn painted(cx: &mut VisualTestContext, selector: &'static str) -> Background {
    let expected = bounds(cx, selector);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let close = |scaled: ScaledPixels, plain: Pixels| {
            (scaled.as_f32() / scale - f32::from(plain)).abs() <= 0.5
        };
        window
            .painted_quads()
            .into_iter()
            .find(|quad| {
                close(quad.bounds.origin.x, expected.origin.x)
                    && close(quad.bounds.origin.y, expected.origin.y)
                    && close(quad.bounds.size.width, expected.size.width)
                    && close(quad.bounds.size.height, expected.size.height)
            })
            .map(|quad| quad.background)
            .unwrap()
    })
}

#[gpui::test]
fn the_parts_take_the_colors_of_the_skin(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Mac);
    for skin in SKINS {
        cx.update(|_, cx| set_skin(cx, skin));
        change(&view, cx, |_| {});
        let look = cx.update(|_, cx| progress_look(skin, palette(cx)));
        assert_eq!(
            painted(cx, TRACK_SELECTOR),
            Background::from(look.rail),
            "{skin:?}"
        );
        assert_eq!(painted(cx, FIRST), Background::from(look.fill), "{skin:?}");
    }
}

#[gpui::test]
fn a_right_to_left_layout_fills_from_the_right(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Mac);
    cx.update(|_, cx| LayoutDirection::Rtl.set_global(cx));
    change(&view, cx, |_| {});
    assert_span(cx, FIRST, 120., 80.);
}

#[gpui::test]
fn the_bar_of_gnome_goes_to_the_end_and_back(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Adwaita);
    change(&view, cx, |harness| harness.indeterminate = true);
    assert_span(cx, FIRST, 0., 40.);
    pass(&view, cx, Duration::from_millis(500));
    assert_span(cx, FIRST, 80., 40.);
    pass(&view, cx, Duration::from_millis(500));
    assert_span(cx, FIRST, 160., 40.);
    pass(&view, cx, Duration::from_millis(500));
    assert_span(cx, FIRST, 80., 40.);
}

#[gpui::test]
fn the_bar_of_the_mac_crosses_from_the_start_of_the_layout(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Mac);
    change(&view, cx, |harness| harness.indeterminate = true);
    // Not yet in.
    assert_span(cx, FIRST, 0., 0.);
    pass(&view, cx, Duration::from_millis(500));
    assert_span(cx, FIRST, 40., 120.);

    // From the right in a right-to-left layout: a quarter of the way is mirrored.
    cx.update(|_, cx| LayoutDirection::Rtl.set_global(cx));
    pass(&view, cx, Duration::from_millis(750));
    assert_span(cx, FIRST, 120., 80.);
}

#[gpui::test]
fn windows_drops_the_track_and_moves_two_bars(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Windows);
    assert!(cx.debug_bounds(SECOND).is_none());
    change(&view, cx, |harness| harness.indeterminate = true);
    assert!(cx.debug_bounds(TRACK_SELECTOR).is_none());
    assert_span(cx, FIRST, -80., 80.);
    assert_span(cx, SECOND, -180., 120.);
    pass(&view, cx, Duration::from_millis(750));
    assert_span(cx, FIRST, 80., 80.);
    assert_span(cx, SECOND, -180., 120.);

    change(&view, cx, |harness| harness.indeterminate = false);
    assert!(cx.debug_bounds(TRACK_SELECTOR).is_some());
    assert_span(cx, FIRST, 0., 80.);
}

#[gpui::test]
fn a_bar_of_the_mac_is_shorter_at_the_ends_and_stays_inside(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Mac);
    change(&view, cx, |harness| harness.indeterminate = true);
    // Half of the bar is yet to come in: only what is inside is drawn, with its round ends.
    pass(&view, cx, Duration::from_millis(125));
    assert_span(cx, FIRST, 0., 40.);
    // Half of it has left.
    pass(&view, cx, Duration::from_millis(750));
    assert_span(cx, FIRST, 160., 40.);
}

#[gpui::test]
fn a_bar_of_windows_is_cut_off_at_the_ends_of_the_control(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Windows);
    change(&view, cx, |harness| harness.indeterminate = true);
    // The short bar halfway in.
    pass(&view, cx, Duration::from_millis(500));
    let control = bounds(cx, CONTROL_SELECTOR);
    assert!(bounds(cx, FIRST).left() < control.left());
    let fill = cx.update(|_, cx| progress_look(Skin::Windows, palette(cx)).fill);
    cx.update(|window, _| {
        let scale = window.scale_factor();
        let quad = window
            .painted_quads()
            .into_iter()
            .find(|quad| quad.background == Background::from(fill))
            .unwrap();
        let shown = quad.content_mask.bounds.origin.x.as_f32() / scale;
        assert!(shown >= f32::from(control.left()) - 0.5, "{shown}");
    });
}

#[gpui::test]
fn with_reduced_motion_one_bar_stands_in_the_middle(cx: &mut TestAppContext) {
    for (skin, width) in [
        (Skin::Mac, 120.),
        (Skin::Windows, 80.),
        (Skin::Adwaita, 40.),
    ] {
        let (view, cx) = open_window(cx, skin);
        cx.update(|_, cx| cx.set_reduce_motion(true));
        change(&view, cx, |harness| harness.indeterminate = true);
        assert_span(cx, FIRST, (WIDTH - width) / 2., width);
        pass(&view, cx, Duration::from_millis(700));
        assert_span(cx, FIRST, (WIDTH - width) / 2., width);
        assert!(cx.debug_bounds(SECOND).is_none(), "{skin:?}");
    }
}

#[gpui::test]
fn the_moving_bar_of_the_mac_fades_toward_where_it_came_from(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Mac);
    // Standing still, the whole bar is inside the control.
    cx.update(|_, cx| cx.set_reduce_motion(true));
    change(&view, cx, |harness| harness.indeterminate = true);
    let fill = cx.update(|_, cx| progress_look(Skin::Mac, palette(cx)).fill);
    // CSS angles: 90 from left to right, 270 from right to left.
    for (direction, angle) in [(LayoutDirection::Ltr, 90.), (LayoutDirection::Rtl, 270.)] {
        cx.update(|_, cx| direction.set_global(cx));
        change(&view, cx, |_| {});
        assert_eq!(
            painted(cx, FIRST),
            linear_gradient(
                angle,
                linear_color_stop(fill.opacity(0.), 0.),
                linear_color_stop(fill, 1.),
            ),
            "{angle}"
        );
    }
}

#[gpui::test]
fn a_progress_bar_without_a_width_draws(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Windows);
    change(&view, cx, |harness| harness.width = 0.);
    assert_eq!(bounds(cx, CONTROL_SELECTOR).size.width, px(0.));
    change(&view, cx, |harness| harness.indeterminate = true);
    pass(&view, cx, Duration::from_millis(500));
    assert_eq!(bounds(cx, CONTROL_SELECTOR).size.width, px(0.));
}
