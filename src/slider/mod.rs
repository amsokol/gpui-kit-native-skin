//! A choice of a number from a range: [`gpui::base::Slider`] and its parts behave, this
//! module draws.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::slider::{SliderEvent, SliderState, SliderValue};
use gpui::base::{
    LogicalStyledExt as _, Slider as BaseSlider, SliderIndicator, SliderThumb, SliderTrack,
};
use gpui::prelude::*;
use gpui::{
    App, BoxShadow, Div, ElementId, Entity, FocusHandle, MouseButton, SharedString, Stateful,
    StyleRefinement, Subscription, Window, div, point, px, relative,
};

use self::look::{SliderLook, SliderPaint, slider_look};
use crate::Skin;
use crate::draw::{GROUP, focus_rings, palette, ring_around};
use crate::glass::glass;
use crate::look::Side;

/// The group of the thumb, which its dot follows under the pointer.
const THUMB_GROUP: &str = "native-skin-slider-thumb-group";
/// How tests find the control.
const CONTROL_SELECTOR: &str = "native-skin-slider";
/// How tests find the filled part of the track.
const FILL_SELECTOR: &str = "native-skin-slider-fill";
/// How tests find the thumb.
const THUMB_SELECTOR: &str = "native-skin-slider-thumb";
/// How tests find the dot in the thumb.
const DOT_SELECTOR: &str = "native-skin-slider-dot";

type ChangeHandler = Rc<dyn Fn(&f32, &mut Window, &mut App)>;

/// A horizontal slider that looks like the system's. The builder methods have the names of
/// those of GPUI Kit's slider and its state.
///
/// The application holds the value: [`Slider::on_change`] reports the new one, and the
/// application gives it back through [`Slider::value`].
///
/// A slider is as wide as its parent. [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    disabled: bool,
    skin: Option<Skin>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl Slider {
    /// A slider with this id, from 0 to 100 in steps of 1, at 0.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.,
            min: 0.,
            max: 100.,
            step: 1.,
            disabled: false,
            skin: None,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Where the thumb stands. A value outside the range shows at its end.
    #[must_use]
    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self
    }

    /// The lowest value, 0 by default.
    #[must_use]
    pub fn min(mut self, min: f32) -> Self {
        self.min = min;
        self
    }

    /// The highest value, 100 by default.
    #[must_use]
    pub fn max(mut self, max: f32) -> Self {
        self.max = max;
        self
    }

    /// What the values the user chooses are apart, counted from the lowest: 1 by default.
    /// A step of 0 takes any value, and the keys then move by a hundredth of the range.
    #[must_use]
    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    /// Whether the slider ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this slider a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the name a screen reader announces: what is being set. A slider needs one.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Calls `handler` with each new value the user chooses, with the pointer, also while
    /// it drags, with the keyboard or through an assistive technology.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// The range and the value as numbers that the base slider can take.
    fn numbers(&self) -> Numbers {
        let finite = |number: f32, otherwise: f32| {
            if number.is_finite() {
                number
            } else {
                otherwise
            }
        };
        let min = finite(self.min, 0.);
        let max = finite(self.max, 100.).max(min);
        Numbers {
            value: finite(self.value, min).max(min).min(max),
            min,
            max,
            step: finite(self.step, 0.).max(0.),
        }
    }
}

impl Styled for Slider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

#[derive(Clone, Copy)]
struct Numbers {
    value: f32,
    min: f32,
    max: f32,
    step: f32,
}

/// What a slider keeps between two frames.
struct Keyed {
    slider: Entity<SliderState>,
    focus: FocusHandle,
    on_change: Option<ChangeHandler>,
    /// The value the application has, or was told last.
    known: f32,
    /// Whether the left button went down on the slider and is not up yet.
    pressed: bool,
    _changes: Subscription,
}

impl Keyed {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let slider = cx.new(|_| SliderState::new());
        let changes = cx.subscribe_in(&slider, window, |keyed, _, event, window, cx| {
            let SliderEvent::Change(value) = event else {
                return;
            };
            let value = value.end();
            // The pointer moving within one step reports that step again and again. A
            // slider without a width has no value under the pointer.
            if !value.is_finite() || value.to_bits() == keyed.known.to_bits() {
                return;
            }
            keyed.known = value;
            if let Some(handler) = keyed.on_change.clone() {
                handler(&value, window, cx);
            }
        });
        Self {
            slider,
            focus: cx.focus_handle(),
            on_change: None,
            known: 0.,
            pressed: false,
            _changes: changes,
        }
    }
}

/// Makes the base slider's state say what the application says.
fn follow(slider: &Entity<SliderState>, numbers: Numbers, window: &mut Window, cx: &mut App) {
    let Numbers {
        value,
        min,
        max,
        step,
    } = numbers;
    slider.update(cx, |state, cx| {
        let same = |a: f32, b: f32| a.to_bits() == b.to_bits();
        if !same(state.min_value(), min)
            || !same(state.max_value(), max)
            || !same(state.step_value(), step)
        {
            // The range can only be built anew. The bounds stay: the pointer needs them.
            let bounds = state.bounds();
            *state = SliderState::new()
                .min(min)
                .max(max)
                .step(step)
                .default_value(value);
            state.set_bounds(bounds);
        } else if state.value() != SliderValue::Single(value) {
            state.set_value(value, window, cx);
        }
    });
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let look = slider_look(skin, palette(cx));
        let numbers = self.numbers();
        let disabled = self.disabled;
        let keyed = window.use_keyed_state(self.id.clone(), cx, Keyed::new);
        let on_change = self.on_change;
        keyed.update(cx, |keyed, _| {
            keyed.on_change = on_change;
            keyed.known = numbers.value;
        });
        let (slider, focus, pressed) = {
            let keyed = keyed.read(cx);
            (keyed.slider.clone(), keyed.focus.clone(), keyed.pressed)
        };
        follow(&slider, numbers, window, cx);

        let focused = focus.is_focused(window);
        // Like the systems, show the ring only to those who move with the keyboard.
        let ring = !disabled && focused && window.last_input_was_keyboard();
        let pressed = pressed && !disabled;
        let paint = if disabled {
            look.states.disabled
        } else if pressed {
            look.states.pressed
        } else {
            look.states.rest
        };
        let position = slider.read(cx).percentage().end;
        let state = State {
            paint,
            disabled,
            pressed,
            ring,
        };

        let mut root = BaseSlider::new(&slider)
            .disabled(disabled)
            // A slider disabled while focused stays where Tab can leave it from.
            .when(!disabled || focused, |this| {
                this.track_focus(&focus.clone().tab_stop(!disabled))
            })
            .when_some(self.accessibility_label, BaseSlider::accessibility_label)
            .relative()
            .w_full()
            .min_w_0()
            .h(px(look.height))
            .min_h(px(look.height))
            .cursor_default();
        root.style().refine(&self.style);

        let around = look.focus_around.filter(|_| ring);
        root.child(
            track(&slider, &keyed, &focus, state)
                .child(rail(&look, state))
                .child(
                    // Invisible: the path of the thumb's center, by which the base slider
                    // tells the value under the pointer.
                    SliderIndicator::new(&slider)
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(px(look.travel_inset))
                        .right(px(look.travel_inset))
                        .child(fill(&look, state, position, cx))
                        .child(thumb(&slider, &look, state, position, cx)),
                ),
        )
        .children(around.map(|area| ring_around(look.focus, area)))
    }
}

/// How one slider stands in this frame.
#[derive(Clone, Copy)]
struct State {
    paint: SliderPaint,
    disabled: bool,
    pressed: bool,
    ring: bool,
}

impl State {
    /// Whether the pointer resting on the slider changes it.
    fn hovers(self) -> bool {
        !self.disabled && !self.pressed
    }
}

/// The part that takes the pointer, over the whole control.
fn track(
    slider: &Entity<SliderState>,
    keyed: &Entity<Keyed>,
    focus: &FocusHandle,
    state: State,
) -> SliderTrack {
    let press = |keyed: &Entity<Keyed>, pressed: bool, cx: &mut App| {
        keyed.update(cx, |keyed, cx| {
            if keyed.pressed != pressed {
                keyed.pressed = pressed;
                cx.notify();
            }
        });
    };
    let (down, up, up_out) = (keyed.clone(), keyed.clone(), keyed.clone());
    let focus = focus.clone();
    SliderTrack::new(slider)
        .disabled(state.disabled)
        .debug_selector(|| CONTROL_SELECTOR.to_owned())
        .group(GROUP)
        .relative()
        .size_full()
        // Read in the capture phase: the base thumb keeps its press to itself.
        .capture_any_mouse_down(move |event, window, cx| {
            if event.button == MouseButton::Left && !state.disabled {
                focus.focus(window, cx);
                press(&down, true, cx);
            }
        })
        .capture_any_mouse_up(move |event, _, cx| {
            if event.button == MouseButton::Left {
                press(&up, false, cx);
            }
        })
        .on_mouse_up_out(MouseButton::Left, move |_, _, cx| press(&up_out, false, cx))
}

/// A line of the track's height, in the middle of the control.
fn line(look: &SliderLook) -> Div {
    div()
        .absolute()
        .top(px((look.height - look.track) / 2.))
        .h(px(look.track))
        .rounded(px(look.track / 2.))
}

fn rail(look: &SliderLook, state: State) -> Div {
    let hover = look.states.hover.rail;
    line(look)
        .left(px(look.track_inset))
        .right(px(look.track_inset))
        .bg(state.paint.rail)
        .when(state.hovers(), |this| {
            this.group_hover(GROUP, |style| style.bg(hover))
        })
}

/// The track from its start, the right one in a right-to-left layout, to the thumb.
fn fill(look: &SliderLook, state: State, position: f32, cx: &App) -> Div {
    let hover = look.states.hover.fill;
    line(look)
        .debug_selector(|| FILL_SELECTOR.to_owned())
        .inset_s(px(look.track_inset - look.travel_inset), cx)
        .inset_e(relative(1. - position), cx)
        .bg(state.paint.fill)
        .when(state.hovers(), |this| {
            this.group_hover(GROUP, |style| style.bg(hover))
        })
}

fn thumb(
    slider: &Entity<SliderState>,
    look: &SliderLook,
    state: State,
    position: f32,
    cx: &App,
) -> SliderThumb {
    let State { paint, .. } = state;
    let hover = look.states.hover;
    // Pressed, the thumb of the Mac is clear glass of a size of its own.
    let knob = look.glass.filter(|_| state.pressed);
    let (width, height, radius) = knob
        .map_or((look.thumb, look.thumb_height, look.thumb_radius), |knob| {
            (knob.width, knob.height, knob.height / 2.)
        });
    let mut shadows = vec![BoxShadow {
        color: paint.thumb_ring,
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(1.),
        inset: false,
    }];
    shadows.extend(
        look.thumb_shadow
            .filter(|_| !state.disabled)
            .map(|shadow| BoxShadow {
                color: shadow.color,
                offset: point(px(0.), px(shadow.offset_y)),
                blur_radius: px(shadow.blur),
                spread_radius: px(0.),
                inset: false,
            }),
    );
    SliderThumb::new(slider)
        .disabled(state.disabled)
        .debug_selector(|| THUMB_SELECTOR.to_owned())
        .group(THUMB_GROUP)
        .absolute()
        .top(px((look.height - height) / 2.))
        .inset_s(relative(position), cx)
        .ms(px(-width / 2.), cx)
        .w(px(width))
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius))
        .when(knob.is_none(), |this| this.bg(paint.thumb).shadow(shadows))
        .children(knob.map(|knob| glass(&knob)))
        .when_some(look.thumb_border, |this, border| {
            this.border_1().border_color(border.color)
        })
        .when(state.hovers(), |this| {
            this.group_hover(GROUP, move |style| style.bg(hover.thumb))
        })
        .children(edge(look))
        .children(dot(look, state))
        .children(
            (state.ring && look.focus_around.is_none())
                .then(|| focus_rings(look.thumb_radius, 0., look.focus))
                .into_iter()
                .flatten(),
        )
}

/// The second line of the thumb's border, on one side.
fn edge(look: &SliderLook) -> Option<Div> {
    look.thumb_border.map(|border| {
        let (side, color) = border.edge;
        div()
            .absolute()
            // Absolute positions count from inside the thumb's border.
            .top(px(-1.))
            .right(px(-1.))
            .bottom(px(-1.))
            .left(px(-1.))
            .rounded(px(look.thumb_radius))
            .map(|this| match side {
                Side::Top => this.border_t_1(),
                Side::Bottom => this.border_b_1(),
            })
            .border_color(color)
    })
}

/// The dot of Windows, whose color follows the pointer on the whole control, and its size
/// the pointer on the thumb. An element of GPUI follows one group under the pointer, so
/// the size is on one element and the color on another that fills it.
fn dot(look: &SliderLook, state: State) -> Option<Stateful<Div>> {
    let sizes = look.dot?;
    let size = if state.disabled {
        sizes.disabled
    } else if state.pressed {
        sizes.pressed
    } else {
        sizes.rest
    };
    let hover = look.states.hover.dot;
    let color = div()
        .size_full()
        .rounded_full()
        .bg(state.paint.dot)
        .when(state.hovers(), |this| {
            this.group_hover(GROUP, move |style| style.bg(hover))
        });
    Some(
        div()
            // Only an element with an id takes a size from the pointer: it is laid out
            // before the group's place is known.
            .id("dot")
            .debug_selector(|| DOT_SELECTOR.to_owned())
            .flex_shrink_0()
            .size(px(size))
            .when(state.hovers(), |this| {
                this.group_hover(THUMB_GROUP, move |style| style.size(px(sizes.hover)))
            })
            .child(color),
    )
}
