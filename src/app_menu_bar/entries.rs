//! The application's menus, as GPUI keeps them, made into the lines of a menu of
//! commands.

use std::rc::Rc;

use gpui::{Action, OwnedMenu, OwnedMenuItem};

use crate::menu::commands::{Command, Entry, Keys, Submenu, Tick};

/// Whether a command of the application has someone to do it now.
type Can<'a> = dyn FnMut(&dyn Action) -> bool + 'a;

/// Whether `menu` has anything to show: a menu of the system alone, such as the Mac's
/// Services, is filled by the system, which is not here.
pub(super) fn can_open(menu: &OwnedMenu) -> bool {
    !menu.disabled
        && menu.items.iter().any(|item| {
            matches!(
                item,
                OwnedMenuItem::Action { .. } | OwnedMenuItem::Submenu(_)
            )
        })
}

/// The lines of a menu, without the lines between groups that have nothing around them.
pub(super) fn entries(items: &[OwnedMenuItem], can: &mut Can) -> Rc<[Entry]> {
    let mut entries = Vec::new();
    for item in items {
        let entry = match item {
            OwnedMenuItem::Separator => {
                if matches!(entries.last(), None | Some(Entry::Separator)) {
                    continue;
                }
                Entry::Separator
            }
            OwnedMenuItem::Submenu(menu) => submenu(menu, can),
            OwnedMenuItem::SystemMenu(_) => continue,
            OwnedMenuItem::Action {
                name,
                action,
                checked,
                disabled,
                ..
            } => Entry::Command(Command {
                label: name.clone().into(),
                icon: None,
                tick: if *checked {
                    Tick::Check(true)
                } else {
                    Tick::None
                },
                keys: Keys::Bound,
                enabled: !disabled && can(action.as_ref()),
                action: Some(action.boxed_clone()),
                on_click: None,
            }),
        };
        entries.push(entry);
    }
    if matches!(entries.last(), Some(Entry::Separator)) {
        entries.pop();
    }
    entries.into()
}

fn submenu(menu: &OwnedMenu, can: &mut Can) -> Entry {
    Entry::Submenu(Submenu {
        label: menu.name.clone(),
        icon: None,
        enabled: can_open(menu),
        entries: entries(&menu.items, can),
    })
}

/// All the menus in one, as under GNOME's button: each a submenu, or the commands of the
/// only one.
pub(super) fn in_one(menus: &[OwnedMenu], can: &mut Can) -> Rc<[Entry]> {
    match menus {
        [only] if !only.disabled => entries(&only.items, can),
        _ => menus.iter().map(|menu| submenu(menu, can)).collect(),
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Menu, MenuItem, OwnedMenu, SystemMenuType, actions};

    use super::{can_open, entries, in_one};
    use crate::menu::commands::{Entry, Tick};

    actions!(app_menu_entries, [Does, Cant]);

    /// Each line in a word or two.
    fn told(entries: &[Entry]) -> Vec<String> {
        entries
            .iter()
            .map(|entry| match entry {
                Entry::Command(command) => {
                    let check = if command.tick == Tick::Check(true) {
                        " checked"
                    } else {
                        ""
                    };
                    let off = if command.enabled { "" } else { " off" };
                    format!("{}{check}{off}", command.label)
                }
                Entry::Submenu(submenu) => {
                    let off = if submenu.enabled { "" } else { " off" };
                    format!("{} >{off}", submenu.label)
                }
                Entry::Header(title) => format!("# {title}"),
                Entry::Separator => "-".to_owned(),
            })
            .collect()
    }

    fn can(action: &dyn gpui::Action) -> bool {
        action.partial_eq(&Does)
    }

    fn file() -> OwnedMenu {
        Menu::new("File")
            .items([
                MenuItem::separator(),
                MenuItem::action("New", Does),
                MenuItem::action("Wrap", Does).checked(true),
                MenuItem::separator(),
                MenuItem::os_submenu("Services", SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action("Nobody", Cant),
                MenuItem::action("Later", Does).disabled(true),
                MenuItem::submenu(Menu::new("Recent")),
                MenuItem::separator(),
            ])
            .owned()
    }

    #[test]
    fn a_menu_of_the_application_becomes_lines() {
        assert_eq!(
            told(&entries(&file().items, &mut can)),
            [
                "New",
                "Wrap checked",
                "-",
                "Nobody off",
                "Later off",
                "Recent > off"
            ]
        );
    }

    #[test]
    fn a_menu_with_nothing_of_its_own_does_not_open() {
        assert!(can_open(&file()));
        assert!(!can_open(&Menu::new("Empty").owned()));
        assert!(!can_open(&Menu::new("Off").disabled(true).owned()));
        let services =
            Menu::new("App").items([MenuItem::os_submenu("Services", SystemMenuType::Services)]);
        assert!(!can_open(&services.owned()));
    }

    #[test]
    fn one_menu_gives_its_commands_and_more_give_submenus() {
        let edit = Menu::new("Edit")
            .items([MenuItem::action("Copy", Does)])
            .owned();
        assert_eq!(
            told(&in_one(std::slice::from_ref(&edit), &mut can)),
            ["Copy"]
        );
        assert_eq!(
            told(&in_one(&[file(), edit], &mut can)),
            ["File >", "Edit >"]
        );
    }
}
