//! Controls for [GPUI Kit](https://gpui-kit.com) that look like those of the system:
//! macOS, Windows 11 and GNOME (Adwaita).
//!
//! The behavior (clicks, focus, keyboard, accessibility) is that of the unstyled
//! controls of `gpui::base`; this crate draws them. Call `gpui::init` first.
//!
//! The crate holds controls only and reads nothing from the system. They take what the
//! window gives them: light or dark from GPUI Kit's theme, the accent from its `primary`
//! color, the font family from the text around them, and for GNOME the text size from
//! [`set_adwaita_text_size`].
//!
//! Each skin is a feature, `macos`, `windows` and `adwaita`, all on by default. At least
//! one is needed.
//!
//! The controls are drawn, not the system's own widgets: [`AlertDialog`],
//! [`AppMenuBar`], [`Breadcrumb`], [`Button`], [`Checkbox`], [`Collapsible`], [`Combobox`],
//! [`ContextMenu`], [`Dialog`], [`GroupBox`] with its [`GroupRow`]s, [`Input`], [`Link`],
//! [`ListBox`] with its [`ListRow`]s, [`MenuButton`], [`NumberInput`], [`Popover`],
//! [`Progress`], [`Radio`] in a [`RadioGroup`], [`Select`], [`Sidebar`], [`Slider`],
//! [`Spinner`], [`Switch`], [`Tabs`], [`Textarea`], [`Toggle`], [`ToggleGroup`] and
//! [`Tooltip`].

// A skin left out leaves behind the helpers, values, imports and parameters that it alone
// used. The build with every skin, the default one, still reports them.
#![cfg_attr(
    not(all(feature = "macos", feature = "windows", feature = "adwaita")),
    allow(
        dead_code,
        unused_imports,
        unused_variables,
        reason = "a skin left out leaves what it alone used"
    )
)]
// Tests may panic. clippy.toml covers `unwrap`, `expect`, `panic!` and indexing;
// the rest of the no-panic lints (Cargo.toml) are allowed here, in test builds only.
#![cfg_attr(
    test,
    allow(
        clippy::disallowed_macros,
        clippy::string_slice,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        reason = "tests may panic"
    )
)]

#[cfg(not(any(feature = "macos", feature = "windows", feature = "adwaita")))]
compile_error!(
    "gpui-kit-native-skin needs a skin: enable at least one of the features `macos`, \
     `windows` and `adwaita`"
);

mod app_menu_bar;
mod breadcrumb;
mod button;
mod checkbox;
mod chooser;
mod collapsible;
mod combobox;
mod context_menu;
mod dialog;
mod draw;
mod glass;
mod group_box;
mod input;
mod link;
mod list_box;
mod look;
mod menu;
mod menu_button;
mod modal;
mod number_input;
mod popover;
mod progress;
mod radio;
mod scroll;
mod select;
mod sidebar;
mod skin;
mod slider;
mod spinner;
mod switch;
mod tabs;
mod textarea;
mod toggle;
mod toggle_group;
mod tooltip;

pub use app_menu_bar::AppMenuBar;
pub use breadcrumb::{Breadcrumb, BreadcrumbItem};
pub use button::Button;
pub use checkbox::Checkbox;
pub use collapsible::Collapsible;
pub use combobox::{Combobox, ComboboxMatching};
pub use context_menu::ContextMenu;
pub use dialog::{AlertDialog, Dialog, DialogAction, DialogClose, DialogLabels, set_dialog_labels};
pub use group_box::{GroupBox, GroupRow};
pub use input::{Input, InputMenuLabels, set_input_menu_labels};
pub use link::Link;
pub use list_box::{ListBox, ListRow};
pub use menu::items::{PopupMenu, PopupMenuItem};
pub use menu_button::MenuButton;
pub use number_input::{NumberInput, NumberInputLabels, set_number_input_labels};
pub use popover::{Popover, PopoverTrigger};
pub use progress::Progress;
pub use radio::{Radio, RadioGroup};
pub use select::{Select, SelectLabels, set_select_labels};
pub use sidebar::Sidebar;
pub use skin::{Skin, set_adwaita_text_size, set_skin, skin};
pub use slider::Slider;
pub use spinner::Spinner;
pub use switch::Switch;
pub use tabs::{Tab, Tabs};
pub use textarea::Textarea;
pub use toggle::Toggle;
pub use toggle_group::ToggleGroup;
pub use tooltip::{Tooltip, TooltipExt};
