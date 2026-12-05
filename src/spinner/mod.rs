//! A wheel that turns while something takes its time: [`gpui::base::Progress`] tells
//! assistive technologies, this module draws.

mod look;
#[cfg(test)]
mod tests;

use std::f32::consts::{PI, TAU};

use gpui::base::Progress as BaseProgress;
use gpui::prelude::*;
use gpui::{
    Animation, AnimationExt as _, App, Bounds, ElementId, Hsla, LineCap, PathBuilder, PathStyle,
    Pixels, Point, SharedString, StrokeOptions, StyleRefinement, Window, canvas, div, point, px,
};

use self::look::{Pose, SPOKES, SpinnerLook, spinner_look, spoke_angle, spoke_opacity};
use crate::Skin;
use crate::draw::palette;

/// How tests find the control.
const CONTROL_SELECTOR: &str = "native-skin-spinner";

/// A spinner that looks like the system's: it turns while something takes an unknown time.
///
/// It takes no input. Each skin has a size of its own; [`Styled`] methods such as `size`
/// apply on top. Unlike GPUI Kit's spinner it needs an id, and has no `Sizable` sizes,
/// icon or easing. [`Spinner::color`] is named as its method.
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    color: Option<Hsla>,
    skin: Option<Skin>,
    accessibility_label: Option<SharedString>,
    style: StyleRefinement,
}

impl Spinner {
    /// A spinner with this id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            color: None,
            skin: None,
            accessibility_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Draws the spinner in this color in place of the skin's, for one that lies on a
    /// colored surface.
    #[must_use]
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// Gives this spinner a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the name a screen reader announces: what is under way. A spinner needs one.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for Spinner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let look = spinner_look(skin, palette(cx), self.color);
        let motion = look.motion;

        let mut root = BaseProgress::new(self.id)
            .indeterminate(true)
            .when_some(self.accessibility_label, BaseProgress::accessibility_label)
            .debug_selector(|| CONTROL_SELECTOR.to_owned())
            .flex_none()
            .size(px(look.size))
            .min_w(px(look.min))
            .min_h(px(look.min));
        root.style().refine(&self.style);

        root.child(if cx.reduce_motion() {
            // An animation would stand at its start, where an arc may have no length.
            div()
                .size_full()
                .child(drawing(motion.still(), look))
                .into_any_element()
        } else {
            div()
                .size_full()
                .with_animation(
                    "native-skin-spinner-turn",
                    Animation::new(motion.period()).repeat(),
                    move |this, time| this.child(drawing(motion.pose(time), look)),
                )
                .into_any_element()
        })
    }
}

/// The spinner as it stands in `pose`, over the whole of its parent.
fn drawing(pose: Pose, look: SpinnerLook) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, (), window, _| paint(pose, &look, bounds, window),
    )
    .size_full()
}

fn paint(pose: Pose, look: &SpinnerLook, bounds: Bounds<Pixels>, window: &mut Window) {
    let side = f32::from(bounds.size.width.min(bounds.size.height));
    let reach = look.motion.reach(side);
    if reach.width <= 0. {
        return;
    }
    let center = bounds.center();
    let at = |angle: f32, radius: f32| {
        point(
            center.x + px(radius * angle.cos()),
            center.y + px(radius * angle.sin()),
        )
    };
    let mut stroke = |color: Hsla, draw: &dyn Fn(&mut PathBuilder)| {
        let mut path =
            PathBuilder::stroke(px(reach.width)).with_style(PathStyle::Stroke(StrokeOptions {
                line_width: reach.width,
                line_cap: LineCap::Round,
                ..StrokeOptions::default()
            }));
        draw(&mut path);
        // A path that cannot be built, as with a size that is not a number, is left out.
        if let Ok(path) = path.build() {
            window.paint_path(path, color);
        }
    };
    let radii: Point<Pixels> = point(px(reach.outer), px(reach.outer));

    match pose {
        Pose::Spokes { head } => {
            for spoke in 0..SPOKES {
                let angle = spoke_angle(spoke);
                let color = look.color.opacity(spoke_opacity(spoke, head));
                stroke(color, &|path| {
                    path.move_to(at(angle, reach.inner));
                    path.line_to(at(angle, reach.outer));
                });
            }
        }
        Pose::Arc { from, sweep } => {
            if let Some(track) = look.track {
                // Two halves: one arc cannot end where it starts.
                stroke(track, &|path| {
                    path.move_to(at(0., reach.outer));
                    path.arc_to(radii, px(0.), false, true, at(PI, reach.outer));
                    path.arc_to(radii, px(0.), false, true, at(TAU, reach.outer));
                });
            }
            // Never of no length: a very short arc still has its round ends, as a dot.
            let sweep = sweep.max(0.001);
            stroke(look.color, &|path| {
                path.move_to(at(from, reach.outer));
                path.arc_to(
                    radii,
                    px(0.),
                    sweep > PI,
                    true,
                    at(from + sweep, reach.outer),
                );
            });
        }
    }
}
