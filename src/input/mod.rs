//! A field for one line of text: [`gpui::base::input::InputState`] edits and
//! [`gpui::base::InputBase`] holds it, this module draws.

pub(crate) mod field;
pub(crate) mod look;
mod menu;
#[cfg(test)]
mod menu_tests;
#[cfg(test)]
mod tests;

use gpui::base::input::InputState;
use gpui::prelude::*;
use gpui::{App, Entity, SharedString, StyleRefinement, Window};

use self::field::{Field, Shape};
use self::look::{InputLook, input_look};
pub use self::menu::{InputMenuLabels, set_input_menu_labels};
use crate::Skin;
use crate::draw::palette;
use crate::skin::text_size;

/// How tests find the field.
pub(crate) const FIELD_SELECTOR: &str = "native-skin-input";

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
        Field {
            state: self.state,
            shape: Shape::Line,
            disabled: self.disabled,
            skin,
            look,
            tooltip: self.tooltip,
            aria_label: self.aria_label,
            style: self.style,
            trailing: Vec::new(),
        }
        .render(window, cx)
    }
}
