//! [`AlertDialog`]: a question the user must answer.

use gpui::prelude::*;
use gpui::{AnyElement, App, ElementId, SharedString, Window};

use super::frame::{self, Kind};
use super::{Common, common_builders};

/// What an alert has that a plain dialog does not.
#[derive(Default)]
pub(super) struct Alert {
    pub(super) icon: Option<AnyElement>,
    pub(super) description: Option<SharedString>,
    pub(super) ok_text: Option<SharedString>,
    pub(super) cancel_text: Option<SharedString>,
    pub(super) show_cancel: bool,
}

/// An alert that looks like the system's: a title, a description and an OK button, with
/// Cancel on request. A click beside it does not close it. The builder methods have the
/// names of those of GPUI Kit's `AlertDialog`.
///
/// ```
/// use gpui_kit_native_skin::{AlertDialog, Button};
///
/// AlertDialog::new("delete")
///     .trigger(Button::new("open-delete").label("Delete…"))
///     .title("Delete the file?")
///     .description("It cannot be brought back.")
///     .confirm()
///     .ok_text("Delete")
///     .on_ok(|_, _, _| true);
/// ```
///
/// The skin orders the two buttons as its system does. Escape cancels and Enter
/// confirms, whichever button has the focus; Space presses that button. Buttons added
/// with [`Self::footer`] take the place of OK and Cancel.
#[derive(IntoElement)]
pub struct AlertDialog {
    common: Common,
    alert: Alert,
}

impl AlertDialog {
    /// A closed alert with this id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            common: Common::new(id.into()),
            alert: Alert::default(),
        }
    }

    /// A picture of what the alert is about, above the title.
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.alert.icon = Some(icon.into_any_element());
        self
    }

    /// The text under the title, which a screen reader reads after the name.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.alert.description = Some(description.into());
        self
    }

    /// Adds the Cancel button.
    #[must_use]
    pub fn confirm(self) -> Self {
        self.show_cancel(true)
    }

    /// Whether there is a Cancel button.
    #[must_use]
    pub fn show_cancel(mut self, show_cancel: bool) -> Self {
        self.alert.show_cancel = show_cancel;
        self
    }

    /// The words of the button that confirms.
    #[must_use]
    pub fn ok_text(mut self, text: impl Into<SharedString>) -> Self {
        self.alert.ok_text = Some(text.into());
        self
    }

    /// The words of the button that cancels.
    #[must_use]
    pub fn cancel_text(mut self, text: impl Into<SharedString>) -> Self {
        self.alert.cancel_text = Some(text.into());
        self
    }

    common_builders!();
}

impl ParentElement for AlertDialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.common.content.extend(elements);
    }
}

impl RenderOnce for AlertDialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        frame::render(self.common, Kind::Alert(self.alert), window, cx)
    }
}
