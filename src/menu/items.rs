//! The menu an application writes, for `MenuButton` and `ContextMenu`.

use std::rc::Rc;

use gpui::component::IconName;
use gpui::{Action, App, SharedString, Window};

use super::commands::{Command, Entry, Keys, OnClick, Submenu, Tick};

/// The commands of a [`crate::MenuButton`] or a [`crate::ContextMenu`], from top to
/// bottom. It is not called `Menu`, which is GPUI's menu of the application.
///
/// A menu is written anew as the window draws, like the options of a [`crate::Select`],
/// so an open one always shows what the application has now.
///
/// ```
/// use gpui_kit_native_skin::{PopupMenu, PopupMenuItem};
///
/// # fn menu(by_name: bool, hidden: bool) -> PopupMenu {
/// PopupMenu::new()
///     .header("Sort By")
///     .item(PopupMenuItem::new("Name").selected(by_name).on_click(|_, _| {}))
///     .item(PopupMenuItem::new("Date").selected(!by_name).on_click(|_, _| {}))
///     .separator()
///     .item(PopupMenuItem::new("Show Hidden Files").checked(hidden).on_click(|_, _| {}))
/// # }
/// ```
#[derive(Default)]
pub struct PopupMenu {
    lines: Vec<Line>,
}

enum Line {
    Item(Box<PopupMenuItem>),
    Header(SharedString),
    Separator,
}

impl PopupMenu {
    /// An empty menu, which does not open until it has a line.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a command, or a submenu.
    #[must_use]
    pub fn item(mut self, item: PopupMenuItem) -> Self {
        self.lines.push(Line::Item(Box::new(item)));
        self
    }

    /// Adds a line between two groups of commands.
    #[must_use]
    pub fn separator(mut self) -> Self {
        self.lines.push(Line::Separator);
        self
    }

    /// Adds the title of the commands after it.
    #[must_use]
    pub fn header(mut self, title: impl Into<SharedString>) -> Self {
        self.lines.push(Line::Header(title.into()));
        self
    }

    pub(crate) fn into_entries(self) -> Rc<[Entry]> {
        self.lines
            .into_iter()
            .map(|line| match line {
                Line::Item(item) => item.into_entry(),
                Line::Header(title) => Entry::Header(title),
                Line::Separator => Entry::Separator,
            })
            .collect()
    }
}

/// One command of a [`PopupMenu`], or a submenu.
///
/// A command does what its `action` says, calls `on_click`, or both. The keys bound to
/// the action are written beside it.
pub struct PopupMenuItem {
    label: SharedString,
    icon: Option<IconName>,
    disabled: bool,
    tick: Tick,
    action: Option<Box<dyn Action>>,
    on_click: Option<OnClick>,
    submenu: Option<PopupMenu>,
}

impl PopupMenuItem {
    /// A command of this name.
    #[must_use]
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
            tick: Tick::None,
            action: None,
            on_click: None,
            submenu: None,
        }
    }

    /// Sets the icon before the label.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Whether the command can't be chosen now.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Makes this a command that is on or off, checked while `checked`. The menu changes
    /// nothing: the application does, as the command is chosen.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.tick = Tick::Check(checked);
        self
    }

    /// Makes this one of a group of which one is `selected`. The commands of a group
    /// are those beside each other; the menu changes nothing itself.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.tick = Tick::Radio(selected);
        self
    }

    /// Sends `action` as the command is chosen, after the menu has closed, from what had
    /// the focus as the menu opened. A handler off that path does not hear it, so an
    /// application's own commands are handled at the window's root.
    #[must_use]
    pub fn action(mut self, action: Box<dyn Action>) -> Self {
        self.action = Some(action);
        self
    }

    /// Calls `handler` as the command is chosen, after the menu has closed and before
    /// the action is sent.
    #[must_use]
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Makes this row open `menu`. It then does nothing else: its action, `on_click`
    /// and check are left aside.
    #[must_use]
    pub fn submenu(mut self, menu: PopupMenu) -> Self {
        self.submenu = Some(menu);
        self
    }

    fn into_entry(self) -> Entry {
        let enabled = !self.disabled;
        match self.submenu {
            Some(menu) => Entry::Submenu(Submenu {
                label: self.label,
                icon: self.icon,
                // A submenu with nothing in it has nothing to open.
                enabled: enabled && !menu.lines.is_empty(),
                entries: menu.into_entries(),
            }),
            None => Entry::Command(Command {
                label: self.label,
                icon: self.icon,
                tick: self.tick,
                keys: Keys::Bound,
                enabled,
                action: self.action,
                on_click: self.on_click,
            }),
        }
    }
}
