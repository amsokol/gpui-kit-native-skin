//! The commands of a field's menu: those of each system, as far as GPUI Kit's field does
//! them (`reference/menu.md`).

use gpui::base::input::{Copy, Cut, Delete, InputContextMenuCapabilities, Paste, SelectAll, Undo};
use gpui::{Action, App, Global, SharedString};

use crate::Skin;
use crate::menu::commands::{Command, Entry, Keys, Tick};

/// What the menu of a field is made of text: English unless the application sets its own
/// with [`set_input_menu_labels`].
///
/// ```no_run
/// use gpui_kit_native_skin::{InputMenuLabels, set_input_menu_labels};
///
/// # fn translate(cx: &mut gpui::App) {
/// let mut labels = InputMenuLabels::default();
/// labels.copy = "Copier".into();
/// set_input_menu_labels(cx, labels);
/// # }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct InputMenuLabels {
    /// Takes the selected text to the clipboard.
    pub cut: SharedString,
    /// Copies the selected text to the clipboard.
    pub copy: SharedString,
    /// Writes the clipboard's text.
    pub paste: SharedString,
    /// Removes the selected text. In the menu of GNOME.
    pub delete: SharedString,
    /// Takes back the last change. In the menu of Windows.
    pub undo: SharedString,
    /// Selects the whole text.
    pub select_all: SharedString,
}

impl Default for InputMenuLabels {
    fn default() -> Self {
        Self {
            cut: "Cut".into(),
            copy: "Copy".into(),
            paste: "Paste".into(),
            delete: "Delete".into(),
            undo: "Undo".into(),
            select_all: "Select All".into(),
        }
    }
}

impl Global for InputMenuLabels {}

/// Sets the text of the menus of all fields.
pub fn set_input_menu_labels(cx: &mut App, labels: InputMenuLabels) {
    cx.set_global(labels);
    cx.refresh_windows();
}

/// The menu of a field of `skin` that can do what `can` says, and `has_value` if it holds
/// text.
pub(super) fn entries(
    skin: Skin,
    can: InputContextMenuCapabilities,
    has_value: bool,
    cx: &App,
) -> Vec<Entry> {
    let labels = cx
        .try_global::<InputMenuLabels>()
        .cloned()
        .unwrap_or_default();
    let editable = can.is_editable();
    let entry = |label: SharedString, keys: &'static str, enabled, action: Box<dyn Action>| {
        // Windows writes the keys beside a command; the others don't here.
        let keys = if shows_keys(skin) {
            Keys::Written(keys.into())
        } else {
            Keys::Unwritten
        };
        Entry::Command(Command {
            label,
            icon: None,
            tick: Tick::None,
            keys,
            enabled,
            action: Some(action),
            on_click: None,
        })
    };
    let cut = entry(
        labels.cut,
        "Ctrl+X",
        editable && can.is_copyable(),
        Box::new(Cut),
    );
    let copy = entry(labels.copy, "Ctrl+C", can.is_copyable(), Box::new(Copy));
    // The field pastes text alone.
    let has_text = cx
        .read_from_clipboard()
        .and_then(|item| item.text())
        .is_some_and(|text| !text.is_empty());
    let paste = entry(
        labels.paste,
        "Ctrl+V",
        editable && has_text,
        Box::new(Paste),
    );
    let select_all = entry(labels.select_all, "Ctrl+A", has_value, Box::new(SelectAll));
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => vec![cut, copy, paste, Entry::Separator, select_all],
        #[cfg(feature = "windows")]
        Skin::Windows => {
            let undo = entry(labels.undo, "Ctrl+Z", editable, Box::new(Undo));
            vec![cut, copy, paste, undo, select_all]
        }
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => {
            let delete = entry(
                labels.delete,
                "Delete",
                editable && can.has_selection(),
                Box::new(Delete),
            );
            vec![cut, copy, paste, delete, Entry::Separator, select_all]
        }
    }
}

fn shows_keys(skin: Skin) -> bool {
    match skin {
        #[cfg(feature = "windows")]
        Skin::Windows => true,
        #[cfg(any(feature = "macos", feature = "adwaita"))]
        _ => false,
    }
}
