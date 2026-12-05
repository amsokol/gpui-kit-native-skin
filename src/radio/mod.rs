//! Radio buttons: [`gpui::base::Radio`] and [`gpui::base::RadioGroup`] behave, this
//! module draws.

mod look;
#[cfg(test)]
mod tests;

use std::cell::OnceCell;
use std::rc::Rc;
use std::sync::Arc;

use gpui::base::{ElementExt as _, Radio as BaseRadio, RadioGroup as BaseRadioGroup};
use gpui::prelude::*;
use gpui::{
    App, Axis, BoxShadow, ElementId, FontWeight, SharedString, Stateful, StyleRefinement, Window,
    div, point, px, transparent_black,
};

use self::look::{RadioLook, radio_look};
use crate::Skin;
use crate::draw::{GROUP, focus_rings, palette, ring_around};
use crate::skin::text_size;
use crate::tooltip::{Control, tooltip};

/// How tests find the circle.
const CIRCLE_SELECTOR: &str = "native-skin-radio-circle";
/// How tests find the dot of a checked radio button.
const DOT_SELECTOR: &str = "native-skin-radio-dot";
/// How tests find the label.
const LABEL_SELECTOR: &str = "native-skin-radio-label";

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type GroupHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// A radio button that looks like the system's, one of several of which one is checked.
/// The builder methods have the names of those of GPUI Kit's radio button.
///
/// Put the radio buttons of one choice in a [`RadioGroup`], which gives them the
/// keyboard of a group. The application holds the value.
///
/// [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Radio {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    disabled: bool,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    /// The place in a group and the group's size, for a screen reader.
    position: Option<(usize, usize)>,
    style: StyleRefinement,
}

impl Radio {
    /// A radio button with this id, unchecked and without a label.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            label: None,
            disabled: false,
            skin: None,
            tooltip: None,
            accessibility_label: None,
            on_change: None,
            position: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the circle has its dot. A [`RadioGroup`] sets this itself.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the text after the circle. A click on it checks too.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Whether the radio button ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this radio button a skin of its own, in place of its group's and of
    /// [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the text shown while the pointer rests on the radio button.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the name a screen reader announces, when the label is not it. A radio button
    /// without a label needs one.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Calls `handler` with `true` when an unchecked radio button is chosen. A group with
    /// a handler of its own calls that one instead.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl From<&'static str> for Radio {
    /// A radio button with this label, which is its id too.
    fn from(label: &'static str) -> Self {
        Self::from(SharedString::from(label))
    }
}

impl From<String> for Radio {
    fn from(label: String) -> Self {
        Self::from(SharedString::from(label))
    }
}

impl From<SharedString> for Radio {
    fn from(label: SharedString) -> Self {
        Self::new(label.clone()).label(label)
    }
}

impl Styled for Radio {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Radio {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = radio_look(skin, self.label.is_some(), palette(cx));
        look.circle.text_size = text_size(skin, look.circle.text_size, cx);
        // A larger text of the user's gets a higher line.
        look.circle.line_height = look
            .circle
            .line_height
            .max((look.circle.text_size * 1.2).ceil());
        let circle_look = look.circle;
        let checked = self.checked;
        let disabled = self.disabled;
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        // Like the systems, show the ring only to those who move with the keyboard.
        let ring = !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard();

        let name = self.accessibility_label.or_else(|| self.label.clone());
        let color = if disabled {
            circle_look.text_disabled
        } else {
            circle_look.text
        };

        let mut radio = BaseRadio::new(self.id.clone())
            .checked(checked)
            .disabled(disabled)
            .track_focus(&focus_handle)
            .group(GROUP)
            .relative()
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap(px(circle_look.gap))
            .cursor_default()
            .whitespace_nowrap()
            .text_size(px(circle_look.text_size))
            .font_weight(FontWeight::NORMAL)
            .text_color(color);

        if let Some(name) = name {
            radio = radio.accessibility_label(name);
        }
        if let Some((position, size)) = self.position {
            radio = radio.set_position(position, size);
        }
        if let Some(handler) = self.on_change {
            radio = radio.on_change(move |next, _, window, cx| handler(&next, window, cx));
        }
        if let Some(text) = self.tooltip {
            // The radio button as this frame draws it, for its tooltip.
            let control = Rc::new(OnceCell::new());
            let drawn = control.clone();
            radio = radio
                .on_prepaint(move |bounds, window, _| {
                    drawn.get_or_init(|| Control {
                        bounds,
                        font: window.text_style().font_family,
                    });
                })
                .tooltip(move |window, cx| {
                    let control = control.get().cloned().unwrap_or_default();
                    tooltip(skin, text.clone(), control, window, cx)
                });
        }
        radio.style().refine(&self.style);

        let around = circle_look.focus_around.filter(|_| ring);
        radio
            .child(
                circle(&look, checked, disabled).children(
                    (ring && circle_look.focus_around.is_none())
                        .then(|| {
                            focus_rings(circle_look.radius, circle_look.border, circle_look.focus)
                        })
                        .into_iter()
                        .flatten(),
                ),
            )
            .children(self.label.map(|label| {
                div()
                    .debug_selector(|| LABEL_SELECTOR.to_owned())
                    .line_height(px(circle_look.line_height))
                    .child(label)
            }))
            .children(around.map(|area| ring_around(circle_look.focus, area)))
    }
}

/// The circle with its dot, which follow the pointer on the whole control.
fn circle(look: &RadioLook, checked: bool, disabled: bool) -> Stateful<gpui::Div> {
    let circle = look.circle;
    let states = if checked { circle.on } else { circle.off };
    let rest = if disabled {
        states.disabled
    } else {
        states.rest
    };
    div()
        .id("circle")
        .debug_selector(|| CIRCLE_SELECTOR.to_owned())
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .size(px(circle.size))
        .rounded(px(circle.radius))
        .border(px(circle.border))
        .border_color(rest.border)
        .bg(rest.fill)
        .when_some(
            circle.shadow.filter(|_| !checked && !disabled),
            |this, shadow| {
                this.shadow(vec![BoxShadow {
                    color: shadow,
                    offset: point(px(0.), px(0.5)),
                    blur_radius: px(1.5),
                    spread_radius: px(0.),
                    inset: false,
                }])
            },
        )
        .when(!disabled, |this| {
            this.group_hover(GROUP, |style| {
                style
                    .bg(states.hover.fill)
                    .border_color(states.hover.border)
            })
            .group_active(GROUP, |style| {
                style
                    .bg(states.pressed.fill)
                    .border_color(states.pressed.border)
            })
        })
        .children(checked.then(|| dot(look, disabled)))
        .children(
            look.pressed_empty_dot
                .filter(|_| !checked && !disabled)
                .map(|size| pressed_empty_dot(size, circle.on.rest.mark)),
        )
}

/// The dot of a checked circle.
fn dot(look: &RadioLook, disabled: bool) -> impl IntoElement + use<> {
    let on = look.circle.on;
    let sizes = look.dot;
    let (size, color) = if disabled {
        (sizes.disabled, on.disabled.mark)
    } else {
        (sizes.rest, on.rest.mark)
    };
    div()
        // Only an element with an id can follow a group's pressed state.
        .id("dot")
        .debug_selector(|| DOT_SELECTOR.to_owned())
        .flex_shrink_0()
        .size(px(size))
        .rounded_full()
        .bg(color)
        .when(!disabled, |this| {
            this.group_hover(GROUP, move |style| {
                style.size(px(sizes.hover)).bg(on.hover.mark)
            })
            .group_active(GROUP, move |style| {
                style.size(px(sizes.pressed)).bg(on.pressed.mark)
            })
        })
}

/// The dot that shows only while an empty circle is pressed.
fn pressed_empty_dot(size: f32, color: gpui::Hsla) -> impl IntoElement {
    div()
        .id("pressed-dot")
        .flex_shrink_0()
        .size(px(size))
        .rounded_full()
        .bg(transparent_black())
        .group_active(GROUP, move |style| style.bg(color))
}

/// Asks for one more frame when the group is new, or a button of it has changed whether
/// it is checked or disabled, as `states` tells.
///
/// `gpui::base::RadioGroup` picks the button that is its tab stop while a frame is laid
/// out, for the buttons to take in the next one. It asks for that frame with
/// `Window::refresh`, which does nothing during a frame. Without this, Tab skips a group
/// just shown, and enters on the button checked before.
fn draw_again_if_changed(
    id: &ElementId,
    states: Vec<(bool, bool)>,
    window: &mut Window,
    cx: &mut App,
) {
    let key = ElementId::NamedChild(Arc::new(id.clone()), "states".into());
    let drawn = window.use_keyed_state(key, cx, |_, _| Vec::new());
    if *drawn.read(cx) != states {
        drawn.update(cx, |drawn, _| *drawn = states);
        window.defer(cx, |window, _| window.refresh());
    }
}

/// Radio buttons of one choice, in a column or a row. The builder methods have the names
/// of those of GPUI Kit's radio group.
///
/// The group is one stop for Tab, on the checked button. The arrow keys move to the next
/// enabled button and check it; Space checks the focused one.
///
/// The application holds the value: [`RadioGroup::on_change`] reports the index chosen,
/// and the application gives it back through [`RadioGroup::selected_index`].
///
/// [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    radios: Vec<Radio>,
    layout: Axis,
    selected_index: Option<usize>,
    disabled: bool,
    skin: Option<Skin>,
    on_change: Option<GroupHandler>,
    style: StyleRefinement,
}

impl RadioGroup {
    /// A group with this id, in a column, with nothing chosen.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            radios: Vec::new(),
            layout: Axis::Vertical,
            selected_index: None,
            disabled: false,
            skin: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// A group in a column.
    pub fn vertical(id: impl Into<ElementId>) -> Self {
        Self::new(id)
    }

    /// A group in a row.
    pub fn horizontal(id: impl Into<ElementId>) -> Self {
        Self::new(id).layout(Axis::Horizontal)
    }

    /// Whether the buttons are in a column or a row.
    #[must_use]
    pub fn layout(mut self, layout: Axis) -> Self {
        self.layout = layout;
        self
    }

    /// Which button is checked, counted from 0.
    #[must_use]
    pub fn selected_index(mut self, index: Option<usize>) -> Self {
        self.selected_index = index;
        self
    }

    /// Whether every button ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this group a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Calls `handler` with the index of the button chosen by a click or the keyboard.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Adds a button.
    #[must_use]
    pub fn child(mut self, radio: impl Into<Radio>) -> Self {
        self.radios.push(radio.into());
        self
    }

    /// Adds buttons.
    #[must_use]
    pub fn children(mut self, radios: impl IntoIterator<Item = impl Into<Radio>>) -> Self {
        self.radios.extend(radios.into_iter().map(Into::into));
        self
    }
}

impl Styled for RadioGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let states = self
            .radios
            .iter()
            .enumerate()
            .map(|(index, radio)| {
                let checked = self.selected_index == Some(index);
                (checked, self.disabled || radio.disabled)
            })
            .collect();
        draw_again_if_changed(&self.id, states, window, cx);
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let spacing = radio_look(skin, true, palette(cx)).spacing;
        let mut group = BaseRadioGroup::new(self.id.clone())
            .axis(self.layout)
            .flex()
            .map(|this| match self.layout {
                Axis::Vertical => this
                    .flex_col()
                    .flex_shrink_0()
                    .items_start()
                    .gap(px(spacing.vertical)),
                // Free to shrink, so that a row too long for its room wraps.
                Axis::Horizontal => this.flex_wrap().items_center().gap(px(spacing.horizontal)),
            });
        group.style().refine(&self.style);

        let root = Arc::new(self.id);
        let total = self.radios.len();
        group.children(
            self.radios
                .into_iter()
                .enumerate()
                .map(|(index, mut radio)| {
                    radio.id = ElementId::NamedChild(root.clone(), index.to_string().into());
                    radio.checked = self.selected_index == Some(index);
                    radio.disabled |= self.disabled;
                    radio.skin = radio.skin.or(self.skin);
                    radio.position = Some((index + 1, total));
                    if let Some(handler) = self.on_change.clone() {
                        radio.on_change =
                            Some(Rc::new(move |_, window, cx| handler(&index, window, cx)));
                    }
                    radio
                }),
        )
    }
}
