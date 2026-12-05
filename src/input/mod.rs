//! A field for one line of text: [`gpui::base::input::InputState`] edits and
//! [`gpui::base::InputBase`] holds it, this module draws.

mod look;
mod menu;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::input::{InputAccessibility, InputEditorStyle, InputState};
use gpui::base::{InputBase, RoleOverride};
use gpui::prelude::*;
use gpui::{
    App, Div, ElementId, Entity, FocusHandle, Focusable as _, Hsla, MouseButton, Role,
    SharedString, StyleRefinement, Window, px, relative,
};

use self::look::{FieldPaint, InputLook, input_look};
pub use self::menu::{InputMenuLabels, set_input_menu_labels};
use crate::Skin;
use crate::draw::{focus_rings, overlay, palette};
use crate::menu::commands::{self, CommandMenu};
use crate::menu::look::commands_look;
use crate::skin::text_size;
use crate::tooltip::{Tooltip, TooltipExt as _};

/// How tests find the field.
const FIELD_SELECTOR: &str = "native-skin-input";

/// A field for one line of text that looks like the system's. The builder methods have the
/// names of those of GPUI Kit's `Input`.
///
/// As with GPUI Kit's, the application holds an [`InputState`], which has the text, the
/// placeholder, whether it is a password, and the events:
///
/// ```no_run
/// use gpui::base::input::InputState;
/// use gpui::prelude::*;
/// use gpui::{App, Entity, Window};
/// use gpui_kit_native_skin::Input;
///
/// // Once, kept by the view.
/// fn state(window: &mut Window, cx: &mut App) -> Entity<InputState> {
///     cx.new(|cx| InputState::new(window, cx).placeholder("Name"))
/// }
///
/// // In `render`.
/// fn field(state: &Entity<InputState>) -> Input {
///     Input::new(state)
/// }
/// ```
///
/// A press of the right button opens the menu of the system's fields, to cut, copy, paste
/// and select. [`set_input_menu_labels`] gives it other text than English. The menu takes
/// the focus, so the state reports a blur while it is open. The field sets the state's
/// `on_context_menu` itself; `InputState::context_menu(false)` turns the menu off.
///
/// A field is as wide as its parent. [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    disabled: bool,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    aria_label: Option<SharedString>,
    style: StyleRefinement,
}

impl Input {
    /// A field that shows and edits `state`. One state belongs to one field.
    #[must_use]
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            skin: None,
            tooltip: None,
            aria_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the field ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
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

    /// Sets the name a screen reader announces. Without it the placeholder is the name.
    #[must_use]
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    fn look(&self, cx: &App) -> (Skin, InputLook) {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = input_look(skin, palette(cx));
        look.text_size = text_size(skin, look.text_size, cx);
        (skin, look)
    }
}

impl Styled for Input {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (skin, look) = self.look(cx);
        let disabled = self.disabled;
        let state = self.state;
        // A disabled field is no stop for Tab.
        let focus = state.focus_handle(cx).tab_stop(!disabled);
        // Its menu having the focus, the field still has it to the eye.
        let focused = !disabled && state.read(cx).has_selection_focus(window, cx);
        let menu = window.use_keyed_state(
            ElementId::from(("native-skin-input-menu", state.entity_id())),
            cx,
            CommandMenu::new,
        );
        follow_presses(&state, focus, skin, &menu, cx);
        let paint = if disabled {
            look.disabled
        } else if focused {
            look.focused
        } else {
            look.rest
        };
        project(&state, &look, paint, disabled, self.aria_label, cx);

        // GPUI Kit's field fades the text of a disabled one by half.
        let text = if disabled {
            doubled(paint.text)
        } else {
            paint.text
        };
        let hover = look.hover.background;
        let editor = state.clone();
        let mut field = InputBase::new(ElementId::from((FIELD_SELECTOR, state.entity_id())))
            .semantic_owner(state.entity_id())
            .focused(focused)
            .disabled(disabled)
            // The editor in it is what a screen reader meets.
            .role(RoleOverride::Presentational)
            .relative()
            .flex()
            .items_center()
            .w_full()
            .min_w_0()
            .h(px(look.height))
            .pl(px(look.padding_left))
            .pr(px(look.padding_right))
            .rounded(px(look.radius))
            .bg(paint.background)
            .text_color(text)
            .text_size(px(look.text_size))
            .line_height(relative(1.3))
            .font_weight(look.text_weight)
            .debug_selector(|| FIELD_SELECTOR.to_owned())
            .when(!disabled, |this| {
                this.cursor_text()
                    // The padding gives focus too. The text takes its own presses.
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if !window.default_prevented() {
                            if !editor.focus_handle(cx).is_focused(window) {
                                editor.update(cx, |state, cx| state.focus(window, cx));
                            }
                            window.prevent_default();
                        }
                    })
            })
            .when(disabled, |this| {
                this.cursor_default()
                    .capture_any_mouse_down(|_, _, cx| cx.stop_propagation())
            })
            .when(!disabled && !focused, |this| {
                this.hover(move |style| style.bg(hover))
            });
        if let Some(text) = self.tooltip {
            field = field.native_tooltip(Tooltip::new(text).skin(skin));
        }
        field.style().refine(&self.style);

        let menu = (!disabled)
            .then(|| {
                let mut look = commands_look(skin, palette(cx));
                look.text_size = text_size(skin, look.text_size, cx);
                commands::render(&menu, &look, cx)
            })
            .flatten();

        field
            .child(border(&look, paint))
            .children(underline(&look, paint))
            .child(state)
            .children(
                look.focus_edge
                    .filter(|_| focused)
                    .map(|color| overlay(look.radius, 0., 0.).border_1().border_color(color)),
            )
            .children(
                look.ring
                    .filter(|_| focused)
                    .map(|ring| focus_rings(look.radius, 0., ring))
                    .into_iter()
                    .flatten(),
            )
            .children(menu)
    }
}

/// Opens `menu` when the state asks for the menu of the field.
fn follow_presses(
    state: &Entity<InputState>,
    owner: FocusHandle,
    skin: Skin,
    menu: &Entity<CommandMenu>,
    cx: &mut App,
) {
    // Weak: the application's state must not keep the menu of a field that is gone.
    let menu = menu.downgrade();
    state.update(cx, |state, _| {
        state.on_context_menu(Rc::new(move |_, can, position, window, cx| {
            if let Some(menu) = menu.upgrade() {
                let entries = menu::entries(skin, can, cx);
                commands::open(&menu, entries, position, owner.clone(), window, cx);
            }
        }));
    });
}

/// A color that is `color` once GPUI Kit's field has faded it by half.
fn doubled(color: Hsla) -> Hsla {
    Hsla {
        a: (color.a * 2.).min(1.),
        ..color
    }
}

/// Tells the state what the editor in the field draws with, and what it is to a screen
/// reader.
fn project(
    state: &Entity<InputState>,
    look: &InputLook,
    paint: FieldPaint,
    disabled: bool,
    label: Option<SharedString>,
    cx: &mut App,
) {
    let placeholder_color = if disabled {
        doubled(paint.placeholder)
    } else {
        paint.placeholder
    };
    let style = InputEditorStyle {
        foreground: paint.text,
        muted_foreground: placeholder_color,
        selection: look.selection,
        caret: look.caret,
        ..InputEditorStyle::default()
    };
    state.update(cx, |state, cx| {
        let presentation = state.presentation();
        let placeholder = Some(presentation.placeholder().clone()).filter(|text| !text.is_empty());
        // A placeholder made from a mask, such as `(___) ___-____`, names nothing.
        let named = placeholder
            .clone()
            .filter(|text| presentation.mask_placeholder() != Some(text.as_ref()));
        let role = if presentation.is_masked() {
            Role::PasswordInput
        } else {
            Role::TextInput
        };
        state.set_accessibility(
            InputAccessibility::new(Some(role))
                .with_label(label.or(named))
                .with_placeholder(placeholder),
        );
        state.set_editor_style(style);
        state.set_disabled(disabled, cx);
    });
}

/// The line around the field.
fn border(look: &InputLook, paint: FieldPaint) -> Div {
    overlay(look.radius, 0., look.border_outset)
        .border_1()
        .border_color(paint.border)
}

/// The line along the bottom of the field.
fn underline(look: &InputLook, paint: FieldPaint) -> Option<Div> {
    paint.underline.map(|(width, color)| {
        overlay(look.radius, 0., 0.)
            .border_b(px(width))
            .border_color(color)
    })
}
