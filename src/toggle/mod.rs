//! A button that stays pressed: [`gpui::base::Toggle`] behaves, the button's face
//! draws it.

#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::Toggle as BaseToggle;
use gpui::component::IconName;
use gpui::prelude::*;
use gpui::{App, ElementId, SharedString, StyleRefinement, Window};

use crate::Skin;
use crate::button::{Face, ring_shown};
use crate::draw::palette;
use crate::look::{Look, toggle_look};
use crate::skin::text_size;

type ClickHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A button that is on or off, drawn as the system's. The application holds the value:
/// give it with [`Toggle::checked`] and take the new one from [`Toggle::on_click`]. The
/// builder methods have the names of those of GPUI Kit's toggle.
///
/// [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Toggle {
    pub(crate) id: ElementId,
    pub(crate) label: Option<SharedString>,
    pub(crate) icon: Option<IconName>,
    pub(crate) checked: bool,
    pub(crate) disabled: bool,
    pub(crate) skin: Option<Skin>,
    pub(crate) tooltip: Option<SharedString>,
    pub(crate) accessibility_label: Option<SharedString>,
    pub(crate) on_click: Option<ClickHandler>,
    pub(crate) style: StyleRefinement,
}

impl Toggle {
    /// A toggle with this id, off, and empty until it gets a label or an icon.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            checked: false,
            disabled: false,
            skin: None,
            tooltip: None,
            accessibility_label: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the text of the toggle. It should not change with the value.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the icon, shown before the label or alone.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Whether the toggle is on.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Whether the toggle ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this toggle a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the text shown while the pointer rests on the toggle.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the name a screen reader announces, when the label is not it. A toggle with
    /// an icon alone needs one.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Calls `handler` with the new value on a click, and on Enter or Space while the
    /// toggle has focus.
    #[must_use]
    pub fn on_click(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Makes the toggle one that opens a popup of this skin: it is on while `open`, and
    /// shows no tooltip then.
    pub(crate) fn opening(mut self, skin: Option<Skin>, open: bool) -> Self {
        self.skin = self.skin.or(skin);
        self.checked = open;
        if open {
            self.tooltip = None;
        }
        self
    }

    /// Its own skin, or else the application's.
    fn effective_skin(&self, cx: &App) -> Skin {
        self.skin.unwrap_or_else(|| crate::skin(cx))
    }

    fn look(&self, cx: &App) -> Look {
        let skin = self.effective_skin(cx);
        let mut look = toggle_look(skin, self.checked, palette(cx));
        look.metrics.text_size = text_size(skin, look.metrics.text_size, cx);
        look
    }
}

impl Styled for Toggle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.effective_skin(cx);
        let look = self.look(cx);
        let disabled = self.disabled;
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let name = self.accessibility_label.or_else(|| self.label.clone());

        let mut toggle = BaseToggle::new(self.id)
            .track_focus(&focus_handle)
            .pressed(self.checked)
            .disabled(disabled);
        if let Some(name) = name {
            toggle = toggle.accessibility_label(name);
        }
        if let Some(handler) = self.on_click {
            toggle = toggle.on_change(move |checked, _, window, cx| handler(&checked, window, cx));
        }
        let face = Face {
            look,
            skin,
            disabled,
            ring: ring_shown(&focus_handle, disabled, window),
            icon: self.icon,
            label: self.label,
            trailing: None,
            tooltip: self.tooltip,
        };
        face.draw(toggle, &self.style)
    }
}
