//! The Liquid Glass of a pressed thumb in macOS 27, imitated: GPUI can't blur or bend
//! what lies under an element, so the glass is clear and has only its light and its rim,
//! and no shadow. The layers of Apple's UI kit and what stands for each are in
//! `reference/switch.md`.

use gpui::prelude::*;
use gpui::{BoxShadow, Div, Hsla, div, point, px};

use crate::look::{black, white};

/// The glass a thumb turns into while it is pressed, around the thumb's center.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GlassKnob {
    pub(crate) width: f32,
    pub(crate) height: f32,
    /// The lines right outside it, the lower one first: color and width.
    pub(crate) rim: [Option<(Hsla, f32)>; 2],
}

impl GlassKnob {
    /// A knob of this size in light or dark.
    pub(crate) fn new(dark: bool, width: f32, height: f32) -> Self {
        let rim = if dark {
            [Some((black(0.2), 1.)), None]
        } else {
            [Some((black(0.15), 1.)), Some((white(0.45), 0.5))]
        };
        Self { width, height, rim }
    }
}

/// A shadow inside an element, `y` pixels down: the light of the glass.
pub(crate) fn inset(color: Hsla, y: f32, blur: f32, spread: f32) -> BoxShadow {
    BoxShadow {
        color,
        offset: point(px(0.), px(y)),
        blur_radius: px(blur),
        spread_radius: px(spread),
        inset: true,
    }
}

/// The light inside a knob, the same in light and dark.
fn light() -> Vec<BoxShadow> {
    vec![
        inset(white(0.4), -4., 0.5, -4.),
        inset(white(0.4), 4., 0.5, -4.),
        inset(white(0.09), -1., 0., -0.25),
        inset(white(0.09), 1., 0., -0.25),
        inset(black(0.05), 20., 20., -20.),
        inset(white(0.2), -40., 10., -40.),
        inset(white(0.2), 40., 10., -40.),
    ]
}

/// What fills a pressed thumb of the knob's size; the thumb itself is left clear.
pub(crate) fn glass(knob: &GlassKnob) -> Div {
    // Not as shadows with a spread: GPUI fills those under the element too, which would
    // show through the clear knob.
    let rim = knob.rim.into_iter().flatten().map(|(color, width)| {
        div()
            .absolute()
            .top(px(-width))
            .right(px(-width))
            .bottom(px(-width))
            .left(px(-width))
            .rounded_full()
            .border(px(width))
            .border_color(color)
    });
    div()
        .absolute()
        .top_0()
        .right_0()
        .bottom_0()
        .left_0()
        .rounded_full()
        .shadow(light())
        .children(rim)
}

#[cfg(test)]
mod tests {
    use super::{GlassKnob, light};

    #[test]
    fn the_light_stays_inside_the_knob() {
        assert!(light().iter().all(|shadow| shadow.inset));
    }

    #[test]
    fn only_a_light_knob_has_a_second_line() {
        let lines =
            [false, true].map(|dark| GlassKnob::new(dark, 50., 31.).rim.iter().flatten().count());
        assert_eq!(lines, [2, 1]);
    }
}
