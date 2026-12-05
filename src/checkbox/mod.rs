//! A check box: [`gpui::base::Checkbox`] behaves, this module draws.

pub(crate) mod look;
#[cfg(test)]
mod tests;

use std::cell::OnceCell;
use std::rc::Rc;

use gpui::base::{Checkbox as BaseCheckbox, CheckboxState, ElementExt as _};
use gpui::prelude::*;
use gpui::{
    App, BoxShadow, ElementId, FontWeight, SharedString, Stateful, StyleRefinement, Window, div,
    point, px, svg,
};

use self::look::{CheckboxLook, checkbox_look};
use crate::Skin;
use crate::draw::{GROUP, focus_rings, palette, ring_around};
use crate::skin::text_size;
use crate::tooltip::{Control, tooltip};

/// How tests find the box.
const BOX_SELECTOR: &str = "native-skin-checkbox-box";
/// How tests find the check mark.
const CHECK_SELECTOR: &str = "native-skin-checkbox-check";
/// How tests find the dash.
const DASH_SELECTOR: &str = "native-skin-checkbox-dash";
/// How tests find the label.
const LABEL_SELECTOR: &str = "native-skin-checkbox-label";

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A check box that looks like the system's. The builder methods have the names of those
/// of GPUI Kit's check box.
///
/// The application holds the value: [`Checkbox::on_change`] reports the new one, and the
/// application gives it back through [`Checkbox::checked`].
///
/// [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    indeterminate: bool,
    label: Option<SharedString>,
    disabled: bool,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl Checkbox {
    /// A check box with this id, unchecked and without a label.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            indeterminate: false,
            label: None,
            disabled: false,
            skin: None,
            tooltip: None,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the box has a check mark.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Whether the box shows a dash, for a value that is neither on nor off, such as
    /// "select all" over a list selected in part. It wins over [`Checkbox::checked`], and
    /// a click reports `true`.
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
        self
    }

    /// Sets the text after the box. A click on it checks too.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Whether the check box ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this check box a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the text shown while the pointer rests on the check box.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the name a screen reader announces, when the label is not it. A check box
    /// without a label needs one.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Calls `handler` with the new value on a click, and on Enter or Space while the
    /// check box has focus.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    fn state(&self) -> CheckboxState {
        if self.indeterminate {
            CheckboxState::Indeterminate
        } else if self.checked {
            CheckboxState::Checked
        } else {
            CheckboxState::Unchecked
        }
    }
}

impl Styled for Checkbox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = checkbox_look(skin, self.label.is_some(), palette(cx));
        look.text_size = text_size(skin, look.text_size, cx);
        // A larger text of the user's gets a higher line.
        look.line_height = look.line_height.max((look.text_size * 1.2).ceil());
        let state = self.state();
        let disabled = self.disabled;
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        // Like the systems, show the ring only to those who move with the keyboard.
        let ring = !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard();

        let name = self.accessibility_label.or_else(|| self.label.clone());
        let color = if disabled {
            look.text_disabled
        } else {
            look.text
        };

        let mut checkbox = BaseCheckbox::new(self.id.clone())
            .state(state)
            .disabled(disabled)
            .track_focus(&focus_handle)
            .group(GROUP)
            .relative()
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap(px(look.gap))
            .cursor_default()
            .whitespace_nowrap()
            .text_size(px(look.text_size))
            .font_weight(FontWeight::NORMAL)
            .text_color(color);

        if let Some(name) = name {
            checkbox = checkbox.accessibility_label(name);
        }
        if let Some(handler) = self.on_change {
            checkbox = checkbox.on_change(move |next, _, window, cx| {
                handler(&(next == CheckboxState::Checked), window, cx);
            });
        }
        if let Some(text) = self.tooltip {
            // The check box as this frame draws it, for its tooltip.
            let control = Rc::new(OnceCell::new());
            let drawn = control.clone();
            checkbox = checkbox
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
        checkbox.style().refine(&self.style);

        let around = look.focus_around.filter(|_| ring);
        checkbox
            .child(
                square(&look, state, disabled).children(
                    (ring && look.focus_around.is_none())
                        .then(|| focus_rings(look.radius, look.border, look.focus))
                        .into_iter()
                        .flatten(),
                ),
            )
            .children(self.label.map(|label| {
                div()
                    .debug_selector(|| LABEL_SELECTOR.to_owned())
                    .line_height(px(look.line_height))
                    .child(label)
            }))
            .children(around.map(|area| ring_around(look.focus, area)))
    }
}

/// The box with its mark, whose colors follow the pointer on the whole control.
fn square(look: &CheckboxLook, state: CheckboxState, disabled: bool) -> Stateful<gpui::Div> {
    let empty = state == CheckboxState::Unchecked;
    let states = if empty { look.off } else { look.on };
    let rest = if disabled {
        states.disabled
    } else {
        states.rest
    };
    let mark = match state {
        CheckboxState::Unchecked => None,
        CheckboxState::Checked => Some((look.check, CHECK_SELECTOR)),
        CheckboxState::Indeterminate => Some((look.dash, DASH_SELECTOR)),
    };
    let size = px(look.mark_size);
    let mark = mark.map(|(shape, selector)| {
        svg()
            // The skin's own shape, which needs nothing from the application's assets.
            .data(shape)
            // Only an element with an id can follow a group's pressed state.
            .id("mark")
            .debug_selector(move || selector.to_owned())
            .flex_shrink_0()
            .size(size)
            .text_color(rest.mark)
            .when(!disabled, |this| {
                this.group_hover(GROUP, |style| style.text_color(states.hover.mark))
                    .group_active(GROUP, |style| style.text_color(states.pressed.mark))
            })
    });
    div()
        .id("box")
        .debug_selector(|| BOX_SELECTOR.to_owned())
        .relative()
        .flex()
        .items_center()
        .justify_center()
        .flex_shrink_0()
        .size(px(look.size))
        .rounded(px(look.radius))
        .border(px(look.border))
        .border_color(rest.border)
        .bg(rest.fill)
        .when_some(
            look.shadow.filter(|_| empty && !disabled),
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
        .children(mark)
}
