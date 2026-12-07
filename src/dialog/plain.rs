//! [`Dialog`]: a modal window with the application's own content.

use gpui::prelude::*;
use gpui::{AnyElement, App, ElementId, Window};

use super::frame::{self, Kind};
use super::{Common, common_builders};

/// A modal dialog that looks like the system's, with the content the application gives
/// it. The builder methods have the names of those of GPUI Kit's `Dialog`.
///
/// It is written in the view, where it is not seen while closed. Open it in one of three
/// ways: [`Self::trigger`], [`Self::handle`] or [`Self::open`].
///
/// ```
/// use gpui::ParentElement as _;
/// use gpui_kit_native_skin::{Button, Dialog, DialogAction, DialogClose};
///
/// Dialog::new("rename")
///     .trigger(Button::new("open-rename").label("Rename…"))
///     .title("Rename the file")
///     .child("The new name…")
///     .footer(DialogClose::new().trigger(|button| button.label("Cancel")))
///     .footer(DialogAction::new().trigger(|button| button.primary().label("Rename")))
///     .on_ok(|_, _, _| true);
/// ```
///
/// Escape cancels and Enter confirms, whichever button has the focus; Space presses
/// that button. The window needs a `gpui::base::Root`, or GPUI Kit's, to keep Tab in
/// the dialog.
#[derive(IntoElement)]
pub struct Dialog {
    common: Common,
    overlay_closable: bool,
}

impl Dialog {
    /// A closed dialog with this id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            common: Common::new(id.into()),
            overlay_closable: false,
        }
    }

    /// Whether a click beside the dialog cancels it. No system does that, so it does
    /// not unless told to.
    #[must_use]
    pub fn overlay_closable(mut self, overlay_closable: bool) -> Self {
        self.overlay_closable = overlay_closable;
        self
    }

    common_builders!();
}

impl ParentElement for Dialog {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.common.content.extend(elements);
    }
}

impl RenderOnce for Dialog {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let kind = Kind::Plain {
            overlay_closable: self.overlay_closable,
        };
        frame::render(self.common, kind, window, cx)
    }
}
