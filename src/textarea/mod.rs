//! A field for several lines of text: [`gpui::base::input::TextareaState`] edits, wraps
//! and scrolls, and the frame and menu are those of [`crate::Input`].

#[cfg(test)]
mod tests;

use gpui::base::input::TextareaState;
use gpui::prelude::*;
use gpui::{App, Entity, SharedString, StyleRefinement, Window};

use crate::Skin;
use crate::draw::palette;
use crate::input::field::{Field, Shape};
use crate::input::look::input_look;
use crate::skin::text_size;

/// A field for several lines of text that looks like the system's. The builder methods
/// have the names of those of GPUI Kit's `Input`.
///
/// As with GPUI Kit's, the application holds a [`TextareaState`], which has the text, the
/// placeholder, how many lines the field shows, and the events:
///
/// ```no_run
/// use gpui::base::input::TextareaState;
/// use gpui::prelude::*;
/// use gpui::{App, Entity, Window};
/// use gpui_kit_native_skin::Textarea;
///
/// // Once, kept by the view.
/// fn state(window: &mut Window, cx: &mut App) -> Entity<TextareaState> {
///     // Between two and six lines tall, by its text. `rows` gives a fixed number.
///     cx.new(|cx| TextareaState::new(window, cx).auto_grow(2, 6))
/// }
///
/// // In `render`.
/// fn field(state: &Entity<TextareaState>) -> Textarea {
///     Textarea::new(state).aria_label("Notes")
/// }
/// ```
///
/// Lines wrap at the words, and a scrollbar drawn as the system's shows while a longer
/// text scrolls. Enter starts a new line.
///
/// The keyboard leaves the field as in the system: in the Windows skin with Tab and
/// Shift+Tab, which therefore don't indent; in the others with Ctrl+Tab and
/// Ctrl+Shift+Tab, while Tab indents.
///
/// A press of the right button opens the menu of the system's fields, to cut, copy, paste
/// and select. [`crate::set_input_menu_labels`] gives it other text than English. The menu
/// takes the focus, so the state reports a blur while it is open. The field sets the
/// state's `on_context_menu` itself; `set_context_menu_enabled(false)` turns the menu off.
///
/// A field is as wide as its parent and as tall as the state's rows. [`Styled`] methods
/// apply on top of the skin's look; a height given with them makes it taller. For a
/// shorter field give the state fewer rows: a smaller height lets the text past the frame.
#[derive(IntoElement)]
pub struct Textarea {
    state: Entity<TextareaState>,
    disabled: bool,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    aria_label: Option<SharedString>,
    style: StyleRefinement,
}

impl Textarea {
    /// A field that shows and edits `state`. One state belongs to one field.
    #[must_use]
    pub fn new(state: &Entity<TextareaState>) -> Self {
        Self {
            state: state.clone(),
            disabled: false,
            skin: None,
            tooltip: None,
            aria_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the field ignores the pointer's presses and the keyboard.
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
}

impl Styled for Textarea {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Textarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = input_look(skin, palette(cx));
        look.text_size = text_size(skin, look.text_size, cx);
        Field {
            state: self.state,
            shape: Shape::Area,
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
