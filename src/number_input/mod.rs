//! A field for a number with buttons that step it: [`gpui::base::NumberInput`] behaves,
//! the field is that of [`crate::Input`], this module draws the buttons.

pub(crate) mod look;
#[cfg(test)]
mod tests;

use gpui::base::input::InputState;
use gpui::base::{
    Button as BaseButton, Decrement, Increment, NumberInput as BaseNumberInput, StepAction,
    step_value,
};
use gpui::prelude::*;
use gpui::{
    Action, AnyElement, App, Entity, Global, SharedString, StyleRefinement, Window, div, px, svg,
};

use self::look::{Arrangement, StepperLook, stepper_look};
use crate::Skin;
use crate::draw::{GROUP, palette};
use crate::input::field::{Field, Shape};
use crate::input::look::{InputLook, input_look};
use crate::skin::text_size;

/// How tests find the button that adds.
const INCREMENT_SELECTOR: &str = "native-skin-increment";
/// How tests find the button that takes away.
const DECREMENT_SELECTOR: &str = "native-skin-decrement";

/// What a screen reader calls the buttons of number fields: English unless the
/// application sets its own with [`set_number_input_labels`].
///
/// ```no_run
/// use gpui_kit_native_skin::{NumberInputLabels, set_number_input_labels};
///
/// # fn translate(cx: &mut gpui::App) {
/// let mut labels = NumberInputLabels::default();
/// labels.increment = "Augmenter".into();
/// set_number_input_labels(cx, labels);
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct NumberInputLabels {
    /// The button that adds a step.
    pub increment: SharedString,
    /// The button that takes a step away.
    pub decrement: SharedString,
}

impl Default for NumberInputLabels {
    fn default() -> Self {
        Self {
            increment: "Increment".into(),
            decrement: "Decrement".into(),
        }
    }
}

impl Global for NumberInputLabels {}

/// Sets the names of the buttons of all number fields.
pub fn set_number_input_labels(cx: &mut App, labels: NumberInputLabels) {
    cx.set_global(labels);
    cx.refresh_windows();
}

/// A field for a number that looks like the system's: a stepper beside it on the Mac,
/// spin buttons in it on Windows and GNOME. The builder methods have the names of those
/// of GPUI Kit's `NumberInput`.
///
/// The application holds an [`InputState`], which has the text, the step and the range:
///
/// ```no_run
/// use gpui::base::input::InputState;
/// use gpui::prelude::*;
/// use gpui::{App, Entity, Window};
/// use gpui_kit_native_skin::NumberInput;
///
/// // Once, kept by the view.
/// fn state(window: &mut Window, cx: &mut App) -> Entity<InputState> {
///     cx.new(|cx| {
///         InputState::new(window, cx)
///             .default_value("1")
///             .step(1.)
///             .min(0.)
///             .max(10.)
///     })
/// }
///
/// // In `render`. `min` and `max` are for the buttons: those of Windows and GNOME are
/// // disabled at the end of the range.
/// fn field(state: &Entity<InputState>) -> NumberInput {
///     NumberInput::new(state)
///         .min(0.)
///         .max(10.)
///         .accessibility_label("Copies")
/// }
/// ```
///
/// The buttons and the Up and Down keys step the value by the state's step, 1 unless set,
/// within its range. The field has the menu of [`crate::Input`].
///
/// A field is as wide as its parent. [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct NumberInput {
    state: Entity<InputState>,
    disabled: bool,
    stepper: bool,
    min: Option<f64>,
    max: Option<f64>,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    style: StyleRefinement,
}

impl NumberInput {
    /// A field that shows and edits the number in `state`. One state belongs to one field.
    #[must_use]
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            stepper: true,
            min: None,
            max: None,
            skin: None,
            tooltip: None,
            accessibility_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the field ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Whether the field has its buttons, as it does unless told otherwise. The Up and
    /// Down keys step the value without them too.
    #[must_use]
    pub fn stepper(mut self, stepper: bool) -> Self {
        self.stepper = stepper;
        self
    }

    /// The least the value can be, as the state's `min`. Windows and GNOME disable the
    /// button that takes a step away at it; the state does the clamping, this only tells
    /// the buttons, as the state does not say.
    #[must_use]
    pub fn min(mut self, min: f64) -> Self {
        self.min = Some(min);
        self
    }

    /// The most the value can be, as the state's `max`. Windows and GNOME disable the
    /// button that adds a step at it. See [`Self::min`].
    #[must_use]
    pub fn max(mut self, max: f64) -> Self {
        self.max = Some(max);
        self
    }

    /// Gives this field a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the text shown while the pointer rests on the field.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the name a screen reader announces.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for NumberInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl NumberInput {
    /// Whether a step by the button that adds, and by the one that takes away, would not
    /// move the value: it is at the end of the range, which the buttons of some systems
    /// show. The state's own check, [`step_value`], tells.
    fn at_the_ends(&self, look: &StepperLook, cx: &App) -> [bool; 2] {
        if !look.stops_at_bounds {
            return [false; 2];
        }
        let value = self.state.read(cx).unmask_value();
        // Any step above 0 gives the same answer.
        let stuck = |action| step_value(&value, action, 1., self.min, self.max).is_none();
        [stuck(StepAction::Increment), stuck(StepAction::Decrement)]
    }
}

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let stepper = stepper_look(skin, palette(cx));
        let mut look = input_look(skin, palette(cx));
        look.text_size = text_size(skin, look.text_size, cx);
        look.padding_left = stepper.padding_left;

        let ends = self.at_the_ends(&stepper, cx);
        let buttons = self
            .stepper
            .then(|| buttons(&self.state, &stepper, &look, self.disabled, ends, cx));
        let (inside, beside) = match (stepper.arrangement, buttons) {
            (_, None) => (Vec::new(), None),
            (
                Arrangement::Stepper {
                    gap,
                    line_width,
                    line,
                },
                Some([up, down]),
            ) => (
                Vec::new(),
                Some((gap, column(up, down, &stepper, line_width, line))),
            ),
            (Arrangement::Spinners { margin }, Some([up, down])) => {
                let row = div()
                    .flex()
                    .flex_shrink_0()
                    .px(px(margin))
                    .child(up)
                    .child(down);
                (vec![row.into_any_element()], None)
            }
            (Arrangement::Divided { .. }, Some([up, down])) => (vec![down, up], None),
        };
        if !inside.is_empty() {
            // The buttons reach the field's end.
            look.padding_right = 0.;
        }

        let field = Field {
            state: self.state.clone(),
            shape: Shape::Line,
            disabled: self.disabled,
            skin,
            look,
            tooltip: self.tooltip,
            aria_label: self.accessibility_label.clone(),
            style: StyleRefinement::default(),
            trailing: inside,
        }
        .render(window, cx);
        let row = div()
            .flex()
            .items_center()
            .w_full()
            .map(|this| match beside {
                Some((gap, column)) => this
                    .gap(px(gap))
                    .child(div().flex_1().min_w_0().child(field))
                    .child(column),
                None => this.child(field),
            });

        let mut number = BaseNumberInput::new(&self.state)
            .disabled(self.disabled)
            // The buttons are drawn here, each system placing them its own way.
            .stepper(false)
            .when_some(self.accessibility_label, |this, label| {
                this.accessibility_label(label)
            })
            .input(row)
            .w_full()
            .min_w_0();
        number.style().refine(&self.style);
        number
    }
}

/// The button that adds and the one that takes away, in that order.
fn buttons(
    state: &Entity<InputState>,
    stepper: &StepperLook,
    field: &InputLook,
    disabled: bool,
    [up_ends, down_ends]: [bool; 2],
    cx: &App,
) -> [AnyElement; 2] {
    let labels = cx
        .try_global::<NumberInputLabels>()
        .cloned()
        .unwrap_or_default();
    let up = button(
        state,
        stepper,
        disabled || up_ends,
        Step {
            id: INCREMENT_SELECTOR,
            label: labels.increment,
            glyph: stepper.up,
            action: || Box::new(Increment),
        },
    );
    let down = button(
        state,
        stepper,
        disabled || down_ends,
        Step {
            id: DECREMENT_SELECTOR,
            label: labels.decrement,
            glyph: stepper.down,
            action: || Box::new(Decrement),
        },
    );
    let radius = px(stepper.radius);
    let (up, down) = match stepper.arrangement {
        Arrangement::Stepper { .. } => (
            up.rounded_tl(radius).rounded_tr(radius),
            down.rounded_bl(radius).rounded_br(radius),
        ),
        Arrangement::Spinners { .. } => (
            up.h(px(stepper.height)).rounded(radius),
            down.h(px(stepper.height)).rounded(radius),
        ),
        Arrangement::Divided { line } => {
            let line = if disabled { line.opacity(0.5) } else { line };
            let part = |button: BaseButton| button.h_full().border_l_1().border_color(line);
            // The one that adds is last, at the field's corners.
            let end = px(field.radius);
            (part(up).rounded_tr(end).rounded_br(end), part(down))
        }
    };
    [up.into_any_element(), down.into_any_element()]
}

/// What tells one button from the other.
struct Step {
    id: &'static str,
    label: SharedString,
    glyph: &'static [u8],
    action: fn() -> Box<dyn Action>,
}

/// One button, without its shape: `disabled` is that of the field, or of the end of the range.
fn button(
    state: &Entity<InputState>,
    look: &StepperLook,
    disabled: bool,
    step: Step,
) -> BaseButton {
    let rest = if disabled { look.disabled } else { look.rest };
    let (hover, pressed) = (look.hover, look.pressed);
    let state = state.clone();
    let id = step.id;
    BaseButton::new(id)
        .accessibility_label(step.label)
        // The editor keeps the focus, and the keyboard has Up and Down.
        .focusable(false)
        .disabled(disabled)
        .debug_selector(move || id.to_owned())
        .group(GROUP)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(px(look.width))
        .bg(rest.fill)
        .cursor_default()
        .when(!disabled, |this| {
            this.hover(move |style| style.bg(hover.fill))
                .active(move |style| style.bg(pressed.fill))
        })
        .on_click(move |_, window, cx| {
            state.update(cx, |state, cx| state.focus(window, cx));
            // Base's number field, around this button, does the step.
            window.dispatch_action((step.action)(), cx);
        })
        .child(
            svg()
                // The skin's own shape, which needs nothing from the application's assets.
                .data(step.glyph)
                // Only an element with an id can follow a group's pressed state.
                .id("glyph")
                .flex_shrink_0()
                .size(px(look.glyph_size))
                .text_color(rest.glyph)
                .when(!disabled, |this| {
                    this.group_hover(GROUP, move |style| style.text_color(hover.glyph))
                        .group_active(GROUP, move |style| style.text_color(pressed.glyph))
                }),
        )
}

/// The Mac's stepper: the two one over the other, and a short line between them.
fn column(
    up: AnyElement,
    down: AnyElement,
    look: &StepperLook,
    line_width: f32,
    line: gpui::Hsla,
) -> AnyElement {
    let half = |button: AnyElement| div().flex().h(px(look.height)).child(button);
    div()
        .relative()
        .flex()
        .flex_col()
        .flex_shrink_0()
        .child(half(up))
        .child(half(down))
        .child(
            div()
                .absolute()
                .top(px(look.height - 0.5))
                .left(px((look.width - line_width) / 2.))
                .w(px(line_width))
                .h(px(1.))
                .rounded(px(0.5))
                .bg(line),
        )
        .into_any_element()
}
