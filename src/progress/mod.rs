//! How much of a piece of work is done: [`gpui::base::Progress`] and its parts tell
//! assistive technologies, this module draws.

mod look;
#[cfg(test)]
mod tests;

use gpui::base::{
    LayoutDirection, LogicalStyledExt as _, Progress as BaseProgress, ProgressIndicator,
    ProgressTrack,
};
use gpui::prelude::*;
use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Background, Div, ElementId, SharedString,
    StyleRefinement, Window, div, linear_color_stop, linear_gradient, px, relative,
};

use self::look::{ProgressLook, progress_look};
use crate::Skin;
use crate::draw::palette;

/// How tests find the control.
const CONTROL_SELECTOR: &str = "native-skin-progress";
/// How tests find the track.
const TRACK_SELECTOR: &str = "native-skin-progress-track";
/// How tests find each filled part, in the order of the bars.
const BAR_SELECTORS: [&str; 2] = ["native-skin-progress-fill", "native-skin-progress-fill-2"];

/// A horizontal progress bar that looks like the system's. [`Progress::value`] and
/// [`Progress::accessibility_label`] are named as those of GPUI Kit's progress,
/// [`Progress::indeterminate`] as that of `gpui::base::Progress` (GPUI Kit's `loading`).
///
/// It takes no input: the application gives the value. A progress bar is as wide as its
/// parent. [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    value: f32,
    indeterminate: bool,
    skin: Option<Skin>,
    accessibility_label: Option<SharedString>,
    style: StyleRefinement,
}

impl Progress {
    /// A progress bar with this id, with nothing done.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.,
            indeterminate: false,
            skin: None,
            accessibility_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// How much is done, in percent. Below 0 or not a number shows as 0, above 100 as 100.
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// Whether the amount of work is unknown. The bar then moves, and the value is neither
    /// shown nor told. It stands still where the application asks for reduced motion.
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Gives this progress bar a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the name a screen reader announces: what is under way. A progress bar needs
    /// one.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for Progress {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let look = progress_look(skin, palette(cx));
        let value = if self.value.is_nan() {
            0.
        } else {
            self.value.clamp(0., 100.)
        };

        let mut root = BaseProgress::new(self.id)
            .value(value)
            .indeterminate(self.indeterminate)
            .when_some(self.accessibility_label, BaseProgress::accessibility_label)
            .debug_selector(|| CONTROL_SELECTOR.to_owned())
            .relative()
            .w_full()
            .min_w_0()
            .h(px(look.height))
            .min_h(px(look.height))
            // Here a moving bar comes in from outside.
            .when(look.motion.clips(), Styled::overflow_hidden);
        root.style().refine(&self.style);

        root.children((!(self.indeterminate && look.bare)).then(|| track(&look)))
            .children(if self.indeterminate {
                moving_bars(&look, cx)
            } else {
                vec![
                    bar(0, &look, look.fill.into())
                        .inset_s(px(0.), cx)
                        .w(relative(value / 100.))
                        .into_any_element(),
                ]
            })
    }
}

fn track(look: &ProgressLook) -> ProgressTrack {
    ProgressTrack::new()
        .absolute()
        .size_full()
        .flex()
        .items_center()
        .child(
            div()
                .debug_selector(|| TRACK_SELECTOR.to_owned())
                .w_full()
                .h(px(look.track))
                .rounded(px(look.track_radius))
                .bg(look.rail)
                .when_some(look.rail_border, |this, color| {
                    this.border(px(0.5)).border_color(color)
                }),
        )
}

/// A filled part, without its place along the track and its width.
fn bar(index: usize, look: &ProgressLook, background: Background) -> ProgressIndicator {
    ProgressIndicator::new()
        .absolute()
        .top_0()
        .bottom_0()
        .child(paint(index, look, background))
}

fn paint(index: usize, look: &ProgressLook, background: Background) -> Div {
    let selector = BAR_SELECTORS.get(index).copied().unwrap_or_default();
    div()
        .debug_selector(|| selector.to_owned())
        .size_full()
        .rounded(px(look.radius))
        .bg(background)
}

/// The bars while the amount of work is unknown.
fn moving_bars(look: &ProgressLook, cx: &App) -> Vec<AnyElement> {
    let motion = look.motion;
    let widths = motion.widths().iter().copied().enumerate();
    let rtl = LayoutDirection::global(cx).is_rtl();
    let background: Background = if motion.fades() {
        // Whole at the front, gone at the back: CSS angles, 90 from left to right.
        linear_gradient(
            if rtl { 270. } else { 90. },
            linear_color_stop(look.fill.opacity(0.), 0.),
            linear_color_stop(look.fill, 1.),
        )
    } else {
        look.fill.into()
    };
    // Standing still, one bar waits in the middle.
    if cx.reduce_motion() {
        return widths
            .take(1)
            .map(|(index, width)| {
                bar(index, look, background)
                    .left(relative((1. - width) / 2.))
                    .w(relative(width))
                    .into_any_element()
            })
            .collect();
    }
    widths
        .map(|(index, width)| {
            bar(index, look, background)
                .with_animation(
                    ("native-skin-progress-bar", index),
                    Animation::new(motion.period()).repeat(),
                    move |bar, time| {
                        let (start, width) = motion.drawn(index, width, time);
                        let bar = bar.w(relative(width));
                        if rtl {
                            bar.right(relative(start))
                        } else {
                            bar.left(relative(start))
                        }
                    },
                )
                .into_any_element()
        })
        .collect()
}
