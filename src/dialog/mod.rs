//! A dialog and an alert: `gpui::base::Dialog` and `AlertDialog` behave, this module
//! draws. It also moves the focus into an open dialog and back, which `gpui::base`
//! leaves to its user.

mod alert;
mod frame;
mod look;
mod plain;
#[cfg(test)]
mod tests;

use std::panic::Location;
use std::rc::Rc;

use gpui::base::actions::{Cancel, Confirm};
use gpui::base::{DialogChangeReason, DialogHandle};
use gpui::prelude::*;
use gpui::{
    Action, AnyElement, App, ClickEvent, ElementId, FocusHandle, Global, Pixels, SharedString,
    Window, div,
};

pub use alert::AlertDialog;
pub use plain::Dialog;

use crate::{Button, Skin};

type Decision = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) -> bool>;
type Closed = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type OpenChange = Rc<dyn Fn(bool, DialogChangeReason, &mut Window, &mut App)>;

/// The words of the buttons a dialog adds by itself. They are English unless the
/// application sets its own with [`set_dialog_labels`].
///
/// ```
/// use gpui_kit_native_skin::{DialogLabels, set_dialog_labels};
///
/// # fn translate(cx: &mut gpui::App) {
/// let mut labels = DialogLabels::default();
/// labels.cancel = "Annuler".into();
/// set_dialog_labels(cx, labels);
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DialogLabels {
    /// The button of an alert that confirms it.
    pub ok: SharedString,
    /// The button of an alert that cancels it.
    pub cancel: SharedString,
    /// The name of the button that closes a dialog at its corner.
    pub close: SharedString,
}

impl Default for DialogLabels {
    fn default() -> Self {
        Self {
            ok: "OK".into(),
            cancel: "Cancel".into(),
            close: "Close".into(),
        }
    }
}

impl Global for DialogLabels {}

/// Sets the words of the buttons that all dialogs add by themselves.
pub fn set_dialog_labels(cx: &mut App, labels: DialogLabels) {
    cx.set_global(labels);
    cx.refresh_windows();
}

/// What a dialog and an alert are both told.
struct Common {
    id: ElementId,
    open: bool,
    handle: Option<DialogHandle>,
    trigger: Option<Button>,
    on_open_change: Option<OpenChange>,
    on_ok: Decision,
    on_cancel: Decision,
    on_close: Closed,
    title: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    width: Option<Pixels>,
    keyboard: bool,
    close_button: Option<bool>,
    skin: Option<Skin>,
    content: Vec<AnyElement>,
    footer: Vec<AnyElement>,
}

impl Common {
    fn new(id: ElementId) -> Self {
        Self {
            id,
            open: false,
            handle: None,
            trigger: None,
            on_open_change: None,
            on_ok: Rc::new(|_, _, _| true),
            on_cancel: Rc::new(|_, _, _| true),
            on_close: Rc::new(|_, _, _| {}),
            title: None,
            accessibility_label: None,
            width: None,
            keyboard: true,
            close_button: None,
            skin: None,
            content: Vec::new(),
            footer: Vec::new(),
        }
    }
}

/// The builder methods that `Dialog` and `AlertDialog` share.
macro_rules! common_builders {
    () => {
        /// Whether the dialog is open, when the application holds that.
        #[must_use]
        pub fn open(mut self, open: bool) -> Self {
            self.common.open = open;
            self
        }

        /// Lets `handle` open and close the dialog, in place of [`Self::open`].
        #[must_use]
        pub fn handle(mut self, handle: gpui::base::DialogHandle) -> Self {
            self.common.handle = Some(handle);
            self
        }

        /// Draws `button` where the dialog is written, and opens the dialog when it is
        /// pressed. The dialog then holds whether it is open: leave [`Self::open`] out.
        #[must_use]
        pub fn trigger(mut self, button: crate::Button) -> Self {
            self.common.trigger = Some(button);
            self
        }

        /// Calls `handler` when the trigger opens the dialog and when the user closes
        /// it. An application that uses [`Self::open`] closes the dialog there.
        #[must_use]
        pub fn on_open_change(
            mut self,
            handler: impl Fn(bool, gpui::base::DialogChangeReason, &mut gpui::Window, &mut gpui::App)
            + 'static,
        ) -> Self {
            self.common.on_open_change = Some(std::rc::Rc::new(handler));
            self
        }

        /// The heading, which also names the dialog to a screen reader.
        #[must_use]
        pub fn title(mut self, title: impl Into<gpui::SharedString>) -> Self {
            self.common.title = Some(title.into());
            self
        }

        /// Calls `handler` on Enter and on the button that confirms. The dialog stays
        /// open when it returns `false`.
        #[must_use]
        pub fn on_ok(
            mut self,
            handler: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) -> bool + 'static,
        ) -> Self {
            self.common.on_ok = std::rc::Rc::new(handler);
            self
        }

        /// Calls `handler` on Escape and on a button that cancels. The dialog stays
        /// open when it returns `false`.
        #[must_use]
        pub fn on_cancel(
            mut self,
            handler: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) -> bool + 'static,
        ) -> Self {
            self.common.on_cancel = std::rc::Rc::new(handler);
            self
        }

        /// Calls `handler` after the user has closed the dialog, in either way.
        #[must_use]
        pub fn on_close(
            mut self,
            handler: impl Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
        ) -> Self {
            self.common.on_close = std::rc::Rc::new(handler);
            self
        }

        /// Makes the dialog this wide, in place of the system's width.
        #[must_use]
        pub fn width(mut self, width: impl Into<gpui::Pixels>) -> Self {
            self.common.width = Some(width.into());
            self
        }

        /// Whether Escape cancels and Enter confirms; they do unless told otherwise.
        #[must_use]
        pub fn keyboard(mut self, keyboard: bool) -> Self {
            self.common.keyboard = keyboard;
            self
        }

        /// Whether there is a button at the top corner that cancels. Only GNOME draws
        /// one by itself, on a [`crate::Dialog`].
        #[must_use]
        pub fn close_button(mut self, close_button: bool) -> Self {
            self.common.close_button = Some(close_button);
            self
        }

        /// Gives this dialog a skin of its own, in place of [`crate::skin`].
        #[must_use]
        pub fn skin(mut self, skin: crate::Skin) -> Self {
            self.common.skin = Some(skin);
            self
        }

        /// Names the dialog for a screen reader, when the title does not.
        #[must_use]
        pub fn accessibility_label(mut self, label: impl Into<gpui::SharedString>) -> Self {
            self.common.accessibility_label = Some(label.into());
            self
        }

        /// Adds a button to the row at the bottom, after those added before. The skin
        /// places and sizes the row.
        #[must_use]
        pub fn footer(mut self, button: impl gpui::IntoElement) -> Self {
            self.common.footer.push(button.into_any_element());
            self
        }
    };
}
use common_builders;

/// A button of a dialog that does what the dialog's `action` does.
#[derive(IntoElement)]
struct Dispatching {
    id: ElementId,
    button: Option<Button>,
    action: Box<dyn Action>,
}

impl Dispatching {
    /// The button `build` makes of one with this `name`.
    fn trigger(mut self, name: &'static str, build: impl FnOnce(Button) -> Button) -> Self {
        self.button = Some(build(Button::new(name)));
        self
    }
}

impl RenderOnce for Dispatching {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A focus node beside the button, from which the action reaches the dialog the
        // button is in, whatever has the focus.
        let anchor: FocusHandle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let action = self.action;
        let button = self.button.map(|button| {
            let anchor = anchor.clone();
            button.then_on_click(move |window, cx| anchor.dispatch_action(&*action, window, cx))
        });
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .child(div().absolute().size_0().track_focus(&anchor))
            .children(button)
    }
}

/// A button that confirms the dialog it is in, as GPUI Kit's `DialogAction` does.
///
/// ```
/// use gpui_kit_native_skin::{Dialog, DialogAction, DialogClose};
///
/// Dialog::new("rename")
///     .footer(DialogClose::new().trigger(|button| button.label("Cancel")))
///     .footer(DialogAction::new().trigger(|button| button.primary().label("Rename")));
/// ```
#[derive(IntoElement)]
pub struct DialogAction(Dispatching);

impl DialogAction {
    /// A button that is empty until [`Self::trigger`] draws it.
    #[must_use]
    #[track_caller]
    pub fn new() -> Self {
        Self(Dispatching {
            id: ElementId::CodeLocation(*Location::caller()),
            button: None,
            action: Box::new(Confirm { secondary: false }),
        })
    }

    /// Draws the button `build` returns. What confirms the dialog is added to it.
    #[must_use]
    pub fn trigger(self, build: impl FnOnce(Button) -> Button) -> Self {
        Self(self.0.trigger("native-skin-dialog-ok", build))
    }
}

impl Default for DialogAction {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for DialogAction {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// A button that cancels the dialog it is in, as GPUI Kit's `DialogClose` does.
#[derive(IntoElement)]
pub struct DialogClose(Dispatching);

impl DialogClose {
    /// A button that is empty until [`Self::trigger`] draws it.
    #[must_use]
    #[track_caller]
    pub fn new() -> Self {
        Self(Dispatching {
            id: ElementId::CodeLocation(*Location::caller()),
            button: None,
            action: Box::new(Cancel),
        })
    }

    /// Draws the button `build` returns. What cancels the dialog is added to it.
    #[must_use]
    pub fn trigger(self, build: impl FnOnce(Button) -> Button) -> Self {
        Self(self.0.trigger("native-skin-dialog-cancel", build))
    }
}

impl Default for DialogClose {
    #[track_caller]
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for DialogClose {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}
