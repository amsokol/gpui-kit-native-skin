# gpui-kit-native-skin

Controls for [GPUI Kit](https://gpui-kit.com) 0.13.0 that look like those of macOS,
Windows 11 and GNOME (Adwaita). The unstyled controls of `gpui::base` do the behavior
(clicks, focus, keyboard, accessibility); this library draws them. They are drawn, not
the system's own widgets.

| Control | Reference |
|---|---|
| `AppMenuBar` | [reference/app-menu-bar.md](reference/app-menu-bar.md), [its menu](reference/menu.md) |
| `Breadcrumb` | [reference/breadcrumb.md](reference/breadcrumb.md) |
| `Button` | [reference/button.md](reference/button.md) |
| `Checkbox` | [reference/checkbox.md](reference/checkbox.md) |
| `Collapsible` | [reference/collapsible.md](reference/collapsible.md) |
| `Combobox` | [reference/combobox.md](reference/combobox.md) |
| `ContextMenu` | [reference/menu.md](reference/menu.md) |
| `Dialog`, `AlertDialog` | [reference/dialog.md](reference/dialog.md) |
| `GroupBox`, `GroupRow` | [reference/group-box.md](reference/group-box.md) |
| `Input` | [reference/input.md](reference/input.md), [its menu](reference/menu.md) |
| `Link` | [reference/link.md](reference/link.md) |
| `ListBox`, `ListRow` | [reference/list-box.md](reference/list-box.md) |
| `MenuButton` | [reference/menu-button.md](reference/menu-button.md), [its menu](reference/menu.md) |
| `NumberInput` | [reference/number-input.md](reference/number-input.md) |
| `Popover` | [reference/popover.md](reference/popover.md) |
| `Progress` | [reference/progress.md](reference/progress.md) |
| `Radio`, `RadioGroup` | [reference/radio.md](reference/radio.md) |
| `Select` | [reference/select.md](reference/select.md) |
| `Sidebar` | [reference/sidebar.md](reference/sidebar.md) |
| `Slider` | [reference/slider.md](reference/slider.md) |
| `Spinner` | [reference/spinner.md](reference/spinner.md) |
| `Switch` | [reference/switch.md](reference/switch.md) |
| `Tabs`, `Tab` | [reference/tabs.md](reference/tabs.md) |
| `Textarea` | [reference/textarea.md](reference/textarea.md), [its scrollbar](reference/scrollbar.md), [its menu](reference/menu.md) |
| `Toggle` | [reference/toggle.md](reference/toggle.md) |
| `ToggleGroup` | [reference/toggle-group.md](reference/toggle-group.md) |
| `Tooltip` | [reference/tooltip.md](reference/tooltip.md) |

Only Linux x86_64 has been looked at by hand. CI, which compiles and tests the library
on Linux, Windows and macOS, each on x86_64 and Arm64, is switched off for now. The Mac
skin shows macOS 27, with the values of Apple's UI kit for it, and has not been compared
with a Mac. Its Liquid Glass is imitated, as GPUI can't blur what lies under an element:
the pressed thumbs of `Switch` and `Slider` are clear, with light and a rim, and the
list of `Select` and `AlertDialog` have the light on an opaque background.

## Features

Each platform's skin is a Cargo feature. All three are on by default:

| Feature | Skin | Its `Skin` variant |
|---|---|---|
| `macos` | macOS 27 | `Skin::Mac` |
| `windows` | Windows 11 | `Skin::Windows` |
| `adwaita` | GNOME (Adwaita) | `Skin::Adwaita` |

To build only some of them, turn the default features off and name the ones wanted:

```toml
gpui-kit-native-skin = { git = "…", rev = "…", default-features = false, features = ["adwaita"] }
```

A skin left out is not built, and `Skin` lacks its variant. Where the system's own skin
is left out, controls take the first that is built of GNOME's, Windows' and the Mac's.
At least one feature is needed.

## Use

```toml
[dependencies]
# The library expects GPUI Kit under this name, at the same version.
gpui = { package = "gpui-kit", version = "=0.13.0" }
gpui-kit-native-skin = { git = "https://github.com/amsokol/gpui-kit-native-skin", rev = "…" }
```

Call `gpui::init` first.

The library holds controls only. It reads nothing from the system and sets up no
window: the controls take what the application's window gives them.

| What | Taken from | To follow the system, as the gallery does |
|---|---|---|
| Light or dark | the mode of GPUI Kit's theme | read the window's appearance |
| Accent | the theme's `primary` | [gallery/src/accent.rs](gallery/src/accent.rs) |
| Font family | the text around the control | [gallery/src/system_font.rs](gallery/src/system_font.rs) |
| GNOME's text size | `set_adwaita_text_size` | the same file |

A control that is bold in its system asks for a bold font. On Linux, GPUI 0.13.0 draws
variable fonts without bold. The library does not patch that; an application may, as
the gallery does with `gallery/vendor/gpui-pre-wgpu.patch`.

```rust
use gpui_kit_native_skin::Button;

Button::new("ok").primary().label("OK").on_click(|_, _, _| {});
```

In `rsx!`:

```rust
<Button("ok") primary label="OK" onClick={|_, _, _| {}} />
```

A breadcrumb takes the path from its first step to the page shown, which is the last. A
step before it is a link if it has a handler:

```rust
use gpui_kit_native_skin::{Breadcrumb, BreadcrumbItem};

Breadcrumb::new()
    .child(BreadcrumbItem::new("Home").on_click(|_, _, _| {}))
    .child("Documents");
```

A check box takes its value and gives back the new one. `indeterminate` shows a dash, for
a "select all" over a list selected in part:

```rust
use gpui_kit_native_skin::Checkbox;

Checkbox::new("terms")
    .label("I agree")
    .checked(true)
    .on_change(|checked, _, _| {});
```

A field for one line of text takes an `InputState` of GPUI Kit, as GPUI Kit's `Input`
does. The application creates it and holds it: it has the text, the placeholder and
whether it is a password, and it reports changes, Enter and focus as `InputEvent`s. The
field is as wide as its parent. A right click opens the system's menu of a field, drawn
by the library, to cut, copy, paste and select; `set_input_menu_labels` translates it:

```rust
use gpui::base::input::InputState;
use gpui::prelude::*;
use gpui_kit_native_skin::Input;

let name = cx.new(|cx| InputState::new(window, cx).placeholder("Name"));
// In `render`:
Input::new(&name).aria_label("Name");
```

A number field takes the same `InputState`, which has its step and range. The buttons,
and the Up and Down keys, step by 1 unless the state says otherwise. The state does not
tell its range to the field, so pass `min` and `max` to it too: in Windows' skin and in
GNOME's the button that cannot move the value is disabled at the end of the range.
`set_number_input_labels` names the buttons for a screen reader in other text than
English.

```rust
use gpui_kit_native_skin::NumberInput;

let count = cx.new(|cx| InputState::new(window, cx).default_value("1").min(0.).max(10.));
NumberInput::new(&count)
    .min(0.)
    .max(10.)
    .accessibility_label("Count");
```

A combo box takes it too: the value is the field's text, which need not be an option.
The list narrows as text is typed, or with `ComboboxMatching::Highlight` stays whole and
highlights the option that the text begins:

```rust
use gpui_kit_native_skin::{Combobox, ComboboxMatching};

Combobox::new(&font)
    .options(["Arial", "Courier", "Garamond"])
    .matching(ComboboxMatching::Highlight)
    .accessibility_label("Font");
```

To choose only from the list, take a `Select`; `searchable` gives its list a field to
find the option with:

```rust
use gpui_kit_native_skin::Select;

Select::new("country")
    .options([(1, "France"), (2, "Germany")])
    .selected(1)
    .searchable(true)
    .on_change(|country, _, _| {});
```

A menu is a `PopupMenu`, written anew as the window draws. A `MenuButton` opens it
below itself, and a `ContextMenu` gives it to what it wraps, on a right click. A command
sends an action, calls `on_click`, or both; the keys bound to the action are written
beside it:

```rust
use gpui_kit_native_skin::{ContextMenu, MenuButton, PopupMenu, PopupMenuItem};

MenuButton::new("view").label("View").menu(
    PopupMenu::new()
        .item(PopupMenuItem::new("Copy").action(Box::new(gpui::base::input::Copy)))
        .separator()
        .item(PopupMenuItem::new("Show Hidden Files").checked(true).on_click(|_, _| {}))
        .item(
            PopupMenuItem::new("Share")
                .submenu(PopupMenu::new().item(PopupMenuItem::new("Mail"))),
        ),
);

ContextMenu::new("canvas")
    .menu(PopupMenu::new().item(PopupMenuItem::new("Paste").on_click(|_, _| {})))
    .child("Right-click here");
```

The application's own menu is what you give `cx.set_menus`. Put an `AppMenuBar` in the
window's title bar: it is a menu bar in Windows' skin, a button with all the menus in
GNOME's, and nothing in the Mac's, where the system shows the menu at the top of the
screen. Handle the actions at the window's root or with `cx.on_action`: a command that
nothing handles can't be chosen. After a second `set_menus`, call `cx.refresh_windows()`.

```rust
use gpui::{Menu, MenuItem, actions};
use gpui_kit_native_skin::AppMenuBar;

actions!(app, [NewWindow]);

cx.set_menus([Menu::new("File").items([MenuItem::action("New Window", NewWindow)])]);
// In the title bar:
AppMenuBar::new("app-menu");
```

A `Popover` shows your own content beside the `Button` or `Toggle` that opens it. It
opens below in the skins of macOS and GNOME and above in Windows', or on the other side
when there is no room; `anchor` picks the side and `arrow(false)` takes the arrow off.

```rust
use gpui::{ParentElement as _, div};
use gpui_kit_native_skin::{Button, Popover};

Popover::new("details")
    .trigger(Button::new("details-button").label("Details"))
    .child(div().child("Edited today."));
```

A `GroupBox` holds the rows of a settings window: a form on macOS, cards on Windows and a
boxed list on GNOME. A `GroupRow` has a title, a description and an icon if you give
them, and your controls at its end. With `on_click` the whole row is a button, with a
chevron. Give each control an accessibility label: the row can't name it.

```rust
use gpui::ParentElement as _;
use gpui::component::IconName;
use gpui_kit_native_skin::{GroupBox, GroupRow, Switch};

GroupBox::new("network")
    .title("Network")
    .row(
        GroupRow::new("wifi", "Wi-Fi")
            .description("Home")
            .child(Switch::new("wifi-switch").accessibility_label("Wi-Fi")),
    )
    .row(GroupRow::new("proxy", "Proxy").icon(IconName::Globe).on_click(|_, _, _| {}));
```

A `ListBox` is a list in a frame to choose one row of: a click or the arrows Up and Down
choose. A `ListRow` has a value, a title, and a description and an icon if you give them.
The list scrolls in the height you give it. Like a `Sidebar`, it holds no choice of its
own: give it `selected` and take the new value in `on_change`.

```rust
use gpui::{Styled as _, px};
use gpui_kit_native_skin::{ListBox, ListRow};

ListBox::new("fruits")
    .row(ListRow::new("apple", "Apple").description("Red"))
    .row(ListRow::new("banana", "Banana").description("Yellow"))
    .selected("apple")
    .on_change(|_value, _window, _cx| {})
    .h(px(240.));
```

A field for several lines takes a `TextareaState`. It wraps the lines at the words, is as
tall as the state's `rows` or grows between the two numbers of `auto_grow`, and shows a
scrollbar drawn as the system's when the text is longer. Enter starts a new line. In the
Windows skin Tab leaves the field; in the others it indents, and Ctrl+Tab leaves:

```rust
use gpui::base::input::TextareaState;
use gpui::prelude::*;
use gpui_kit_native_skin::Textarea;

let notes = cx.new(|cx| TextareaState::new(window, cx).auto_grow(2, 6));
// In `render`:
Textarea::new(&notes).aria_label("Notes");
```

A radio group takes its buttons and which one is checked, and gives back the index chosen.
It is one stop for Tab; the arrow keys choose within it:

```rust
use gpui_kit_native_skin::RadioGroup;

RadioGroup::vertical("size")
    .children(["Small", "Large"])
    .selected_index(Some(0))
    .on_change(|index, _, _| {});
```

A select takes its options and the chosen value, and gives back the new one:

```rust
use gpui_kit_native_skin::Select;

Select::new("size")
    .options([(1, "Small"), (2, "Large")])
    .selected(1)
    .on_change(|chosen, _, _| {});
```

A sidebar takes its items and the current one, and gives back the one chosen. It fills
the height it is given; give it a width:

```rust
use gpui::Styled as _;
use gpui_kit_native_skin::Sidebar;

Sidebar::new("pages")
    .items([(1, "General"), (2, "Network")])
    .selected(1)
    .w(gpui::px(200.))
    .on_change(|chosen, _, _| {});
```

A slider takes its value and range, and gives back each new value, also while dragged.
It is as wide as its parent:

```rust
use gpui_kit_native_skin::Slider;

Slider::new("volume")
    .accessibility_label("Volume")
    .value(30.)
    .on_change(|value, _, _| {});
```

A progress bar shows a value in percent, or moves while the amount of work is unknown:

```rust
use gpui_kit_native_skin::Progress;

Progress::new("download").accessibility_label("Download").value(40.);
Progress::new("search").accessibility_label("Search").indeterminate(true);
```

A spinner turns while something takes an unknown time. Each skin has a size of its own,
and `size` sets another:

```rust
use gpui::prelude::*;
use gpui_kit_native_skin::Spinner;

Spinner::new("search").accessibility_label("Searching");
Spinner::new("sync").accessibility_label("Syncing").size(gpui::px(16.));
```

A collapsible shows and hides what is under its header. It takes whether it is open,
and gives back the new value:

```rust
use gpui_kit_native_skin::Collapsible;

Collapsible::new("advanced")
    .title("Advanced")
    .open(true)
    .content("Settings that few need.")
    .on_change(|open, _, _| {});
```

Tabs show one of several views. The application holds which one is selected, takes the
new one from `on_click`, and gives the content of that one alone:

```rust
use gpui_kit_native_skin::{Tab, Tabs};

Tabs::new("settings")
    .child(Tab::new().label("General"))
    .child(Tab::new().label("Accounts"))
    .selected_index(0)
    .content("What the General tab shows.")
    .on_click(|index, _, _| {});
```

A dialog is written in the view, where it is not seen while closed. Its `trigger` opens
it; `open` or a `DialogHandle` may be used instead. It takes the focus, gives it back,
cancels on Escape and confirms on Enter:

```rust
use gpui::ParentElement as _;
use gpui_kit_native_skin::{AlertDialog, Button, Dialog, DialogAction, DialogClose};

Dialog::new("rename")
    .trigger(Button::new("open-rename").label("Rename…"))
    .title("Rename the file")
    .child("The new name…")
    .footer(DialogClose::new().trigger(|button| button.label("Cancel")))
    .footer(DialogAction::new().trigger(|button| button.primary().label("Rename")))
    .on_ok(|_, _, _| true);

AlertDialog::new("delete")
    .trigger(Button::new("open-delete").label("Delete…"))
    .title("Delete the file?")
    .description("It cannot be brought back.")
    .confirm()
    .ok_text("Delete")
    .on_ok(|_, _, _| true);
```

The window needs a `gpui::base::Root`, or GPUI Kit's, to keep Tab in the dialog;
`gpui::open_window` adds one. `set_dialog_labels` translates "OK", "Cancel" and "Close".

A link shows its children. A click opens `href` in the system's browser, and then calls
`on_click`; `open_with` opens it inside the application instead:

```rust
use gpui::ParentElement as _;
use gpui_kit_native_skin::Link;

Link::new("docs").href("https://gpui-kit.com").child("Documentation");
```

A toggle is a button that stays pressed. It takes its value and gives back the new one:

```rust
use gpui_kit_native_skin::Toggle;

Toggle::new("bold")
    .label("Bold")
    .checked(true)
    .on_click(|checked, _, _| {});
```

A toggle group takes toggles and gives back the new value of every one. `segmented` draws
them as one control; `single` lets at most one be on:

```rust
use gpui_kit_native_skin::{Toggle, ToggleGroup};

ToggleGroup::new("side")
    .segmented()
    .single()
    .child(Toggle::new("left").label("Left").checked(true))
    .child(Toggle::new("right").label("Right"))
    .on_click(|values, _, _| {});
```

A switch takes its value, and gives back the new one:

```rust
use gpui_kit_native_skin::Switch;

Switch::new("wifi")
    .label("Wi-Fi")
    .checked(true)
    .on_change(|checked, _, _| {});
```

The controls have a `tooltip` method. For an element of the application's own,
`native_tooltip` places the tooltip by that element, and `Tooltip::build` takes the place
of that of GPUI Kit's `Tooltip`, below or above the pointer:

```rust
use gpui::prelude::*;
use gpui_kit_native_skin::{Tooltip, TooltipExt as _};

gpui::div().id("add").native_tooltip("Add");
gpui::div()
    .id("remove")
    .tooltip(|window, cx| Tooltip::new("Remove").build(window, cx));
```

Each control takes the skin of the system it runs on. `set_skin` chooses another for
all of them, and a control's `skin` method for that one.

An application with [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) has to
allow this git repository in `[sources].allow-git`. What has changed is in
[CHANGELOG.md](CHANGELOG.md).

## Look at the controls

```bash
cargo run -p gallery
```

The gallery is an application in `gallery/`. The sidebar chooses the control shown. Two
selects in its title bar choose the platform and light or dark, so every skin can be
seen on any system. The fonts are those of the system
it runs on, so another system's skin is not exact there.

## Build

Rust comes from `rust-toolchain.toml`, the other tools from `mise.toml`. On Debian and
Ubuntu GPUI needs:

```bash
sudo apt-get install -y libfontconfig1-dev libwayland-dev libx11-dev libxcb1-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libxkbcommon-dev libxkbcommon-x11-dev
```

```bash
mise run gate     # before a commit
```

## License

Apache-2.0. The skills in `.claude/skills/` are copies from GPUI Kit (Apache-2.0).
