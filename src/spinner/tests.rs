//! Spinners in a window: how large they are, and when they ask for frames. What they
//! paint is paths, which a test cannot read back: the unit tests of the look cover that.

use gpui::{
    Context, IntoElement, ParentElement as _, Pixels, Render, Size, Styled as _, TestAppContext,
    VisualTestContext, Window, div, px, size,
};

use super::{CONTROL_SELECTOR, Spinner};
use crate::{Skin, set_skin};

const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

struct Harness {
    /// The size the application asks for, if it does.
    side: Option<f32>,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let spinner = Spinner::new("search").accessibility_label("Searching");
        div()
            .size(px(400.))
            .p(px(20.))
            .flex()
            .items_start()
            .child(match self.side {
                Some(side) => spinner.size(px(side)),
                None => spinner,
            })
    }
}

fn open_window(
    cx: &mut TestAppContext,
    skin: Skin,
) -> (gpui::Entity<Harness>, &mut VisualTestContext) {
    cx.update(|cx| {
        gpui::init(cx);
        set_skin(cx, skin);
    });
    let (view, cx) = cx.add_window_view(|_, _| Harness { side: None });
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

fn measured(cx: &mut VisualTestContext) -> Size<Pixels> {
    cx.debug_bounds(CONTROL_SELECTOR).unwrap().size
}

fn square(side: f32) -> Size<Pixels> {
    size(px(side), px(side))
}

#[gpui::test]
fn each_skin_has_a_size_of_its_own_and_takes_another(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Mac);
    // Of itself, when asked for 48 px, and when asked for 8 px.
    for (skin, own, large, small) in [
        (Skin::Mac, 32., 48., 8.),
        (Skin::Windows, 32., 48., 16.),
        (Skin::Adwaita, 16., 48., 16.),
    ] {
        cx.update(|_, cx| set_skin(cx, skin));
        for (side, expected) in [(None, own), (Some(48.), large), (Some(8.), small)] {
            change(&view, cx, |harness| harness.side = side);
            assert_eq!(measured(cx), square(expected), "{skin:?} {side:?}");
        }
    }
}

#[gpui::test]
fn a_spinner_asks_for_frames_unless_motion_is_reduced(cx: &mut TestAppContext) {
    for skin in SKINS {
        for reduced in [false, true] {
            let (view, cx) = open_window(cx, skin);
            cx.update(|_, cx| cx.set_reduce_motion(reduced));
            change(&view, cx, |_| {});
            // Frames asked for before the setting changed are delivered first.
            cx.update(Window::simulate_next_frame);
            draw(cx);
            let asked = cx.update(Window::simulate_next_frame);
            assert_eq!(asked == 0, reduced, "{skin:?} {reduced}: {asked}");
        }
    }
}

#[gpui::test]
fn a_spinner_without_a_size_draws(cx: &mut TestAppContext) {
    let (view, cx) = open_window(cx, Skin::Mac);
    change(&view, cx, |harness| harness.side = Some(0.));
    assert_eq!(measured(cx), square(0.));
}
