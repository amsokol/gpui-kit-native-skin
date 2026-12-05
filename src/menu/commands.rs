//! A menu of commands, opened at a place in the window. GPUI Kit has no such menu in
//! `gpui::base`, so this is the one behavior the library has of its own.

use std::rc::Rc;

use gpui::base::{DeferredPopover, GlobalState, POPUP_PRIORITY};
use gpui::prelude::*;
use gpui::{
    Action, App, Context, Entity, FocusHandle, MouseButton, Pixels, Point, Role, SharedString,
    Subscription, Window, anchored, deferred, div, px, transparent_black,
};

use super::look::{MenuLook, RowPaint};
use super::{panel, row, separator};

/// How tests find the menu and its commands.
pub(crate) const MENU_SELECTOR: &str = "native-skin-menu";
pub(crate) const COMMAND_SELECTOR: &str = "native-skin-command";

/// How near the window's edge a menu goes.
const WINDOW_MARGIN: f32 = 8.;

/// A command: what it is called, the keys that do it too, and what it does.
pub(crate) struct Command {
    pub(crate) label: SharedString,
    pub(crate) shortcut: Option<SharedString>,
    pub(crate) enabled: bool,
    pub(crate) action: Box<dyn Action>,
}

/// One line of a menu.
pub(crate) enum Entry {
    Command(Command),
    Separator,
}

impl Entry {
    fn command(&self) -> Option<&Command> {
        match self {
            Self::Command(command) => Some(command),
            Self::Separator => None,
        }
    }

    /// Whether the pointer and the keyboard can be on this line.
    fn can_be_chosen(&self) -> bool {
        self.command().is_some_and(|command| command.enabled)
    }
}

/// What a menu keeps between two frames.
pub(crate) struct CommandMenu {
    open: Option<Open>,
    focus: FocusHandle,
    _blur: Subscription,
    _keys: Subscription,
}

struct Open {
    position: Point<Pixels>,
    entries: Rc<[Entry]>,
    highlighted: Option<usize>,
    /// What had the focus, which gets it back and then the command chosen.
    owner: FocusHandle,
    /// Held while the menu is up, which tells Base that a popup is.
    _popover: DeferredPopover,
}

impl CommandMenu {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // The focus moving elsewhere closes the menu.
        let blur = cx.on_blur(&focus, window, |menu, _, cx| {
            menu.open = None;
            cx.notify();
        });
        // Read before any key binding: the menu is drawn inside what has the bindings of
        // its own, such as a window's for Tab.
        let menu = cx.weak_entity();
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            let Some(menu) = menu.upgrade() else {
                return;
            };
            let keystroke = &event.keystroke;
            let modifiers = keystroke.modifiers;
            if modifiers.control || modifiers.alt || modifiers.platform {
                return;
            }
            let state = menu.read(cx);
            let Some(open) = state.open.as_ref() else {
                return;
            };
            if !state.focus.is_focused(window) {
                return;
            }
            let highlighted = open.highlighted;
            let entries = open.entries.clone();
            let next = match keystroke.key.as_str() {
                "down" => step(&entries, highlighted, true),
                "up" => step(&entries, highlighted, false),
                "home" => step(&entries, None, true),
                "end" => step(&entries, None, false),
                "enter" | "space" => {
                    cx.stop_propagation();
                    if let Some(index) = highlighted {
                        choose(&menu, index, window, cx);
                    }
                    return;
                }
                "escape" | "tab" => {
                    cx.stop_propagation();
                    close(&menu, window, cx);
                    return;
                }
                _ => return,
            };
            cx.stop_propagation();
            highlight(&menu, next, cx);
        });
        Self {
            open: None,
            focus,
            _blur: blur,
            _keys: keys,
        }
    }
}

/// The line after `from`, or before it, that can be chosen; `from` itself at the end.
/// Without `from`, the first or the last that can.
fn step(entries: &[Entry], from: Option<usize>, down: bool) -> Option<usize> {
    let mut chosen = entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.can_be_chosen())
        .map(|(index, _)| index);
    let next = match (from, down) {
        (None, true) => chosen.next(),
        (None, false) => chosen.next_back(),
        (Some(from), true) => chosen.find(|index| *index > from),
        (Some(from), false) => chosen.take_while(|index| *index < from).last(),
    };
    next.or(from)
}

/// Opens the menu with its top left corner at `position`, and gives it the focus.
pub(crate) fn open(
    menu: &Entity<CommandMenu>,
    entries: Vec<Entry>,
    position: Point<Pixels>,
    owner: FocusHandle,
    window: &mut Window,
    cx: &mut App,
) {
    let popover = GlobalState::register_deferred_popover(cx);
    let focus = menu.update(cx, |menu, cx| {
        menu.open = Some(Open {
            position,
            entries: entries.into(),
            highlighted: None,
            owner,
            _popover: popover,
        });
        cx.notify();
        menu.focus.clone()
    });
    focus.focus(window, cx);
}

/// Closes the menu and gives the focus back.
fn close(menu: &Entity<CommandMenu>, window: &mut Window, cx: &mut App) {
    let owner = menu.update(cx, |menu, cx| {
        cx.notify();
        menu.open.take().map(|open| open.owner)
    });
    if let Some(owner) = owner {
        owner.focus(window, cx);
    }
}

/// Closes the menu, and does the command at `index` where the focus went back to.
fn choose(menu: &Entity<CommandMenu>, index: usize, window: &mut Window, cx: &mut App) {
    let action = menu
        .read(cx)
        .open
        .as_ref()
        .and_then(|open| open.entries.get(index))
        .and_then(Entry::command)
        .filter(|command| command.enabled)
        .map(|command| command.action.boxed_clone());
    let Some(action) = action else {
        return;
    };
    close(menu, window, cx);
    window.dispatch_action(action, cx);
}

fn highlight(menu: &Entity<CommandMenu>, index: Option<usize>, cx: &mut App) {
    menu.update(cx, |menu, cx| {
        if let Some(open) = menu.open.as_mut()
            && open.highlighted != index
        {
            open.highlighted = index;
            cx.notify();
        }
    });
}

/// The menu, over everything else, while it is open.
pub(crate) fn render(
    menu: &Entity<CommandMenu>,
    look: &MenuLook,
    cx: &App,
) -> Option<impl IntoElement + use<>> {
    let state = menu.read(cx);
    let open = state.open.as_ref()?;
    let rows =
        open.entries
            .iter()
            .enumerate()
            .map(|(index, entry)| match entry.command() {
                Some(command) => line(menu, look, index, command, open.highlighted == Some(index))
                    .into_any_element(),
                None => separator(look).into_any_element(),
            });
    let outside = menu.clone();
    let list = panel("commands", look, px(0.))
        .debug_selector(|| MENU_SELECTOR.to_owned())
        .role(Role::Menu)
        .track_focus(&state.focus)
        .occlude()
        .on_mouse_down(MouseButton::Left, keep)
        .on_mouse_down(MouseButton::Right, keep)
        .on_mouse_down_out(move |_, window, cx| close(&outside, window, cx))
        .children(rows);
    Some(
        deferred(
            anchored()
                .position(open.position)
                .snap_to_window_with_margin(px(WINDOW_MARGIN))
                .child(list),
        )
        .with_priority(POPUP_PRIORITY),
    )
}

/// A press on the menu: it keeps the focus, and what is under it gets nothing.
fn keep(_: &gpui::MouseDownEvent, window: &mut Window, cx: &mut App) {
    window.prevent_default();
    cx.stop_propagation();
}

/// The row of one command.
fn line(
    menu: &Entity<CommandMenu>,
    look: &MenuLook,
    index: usize,
    command: &Command,
    highlighted: bool,
) -> impl IntoElement + use<> {
    let enabled = command.enabled;
    let paint = if !enabled {
        RowPaint {
            background: transparent_black(),
            foreground: look.disabled,
        }
    } else if highlighted {
        look.highlighted
    } else {
        look.row
    };
    let shortcut_color = if enabled {
        look.shortcut
    } else {
        look.disabled
    };
    let (over, clicked) = (menu.clone(), menu.clone());
    row(("command", index), look, paint)
        .debug_selector(|| format!("{COMMAND_SELECTOR}-{index}"))
        .my(px(look.row_margin))
        .role(Role::MenuItem)
        .aria_label(command.label.clone())
        .when(
            highlighted,
            StatefulInteractiveElement::aria_active_descendant,
        )
        .when(enabled, |this| {
            this.on_hover(move |hovered, _, cx| {
                // The pointer leaving a row takes its highlight, unless another has it.
                let now = over
                    .read(cx)
                    .open
                    .as_ref()
                    .and_then(|open| open.highlighted);
                if *hovered {
                    highlight(&over, Some(index), cx);
                } else if now == Some(index) {
                    highlight(&over, None, cx);
                }
            })
            .on_click(move |_, window, cx| choose(&clicked, index, window, cx))
        })
        .child(div().flex_1().child(command.label.clone()))
        .children(command.shortcut.clone().map(|keys| {
            div()
                .pl(px(look.shortcut_gap))
                .text_size(px(look.shortcut_size))
                .text_color(shortcut_color)
                .child(keys)
        }))
}

#[cfg(test)]
mod tests {
    use gpui::base::input::Copy;

    use super::{Command, Entry, step};

    fn command(enabled: bool) -> Entry {
        Entry::Command(Command {
            label: "Copy".into(),
            shortcut: None,
            enabled,
            action: Box::new(Copy),
        })
    }

    #[test]
    fn the_keyboard_passes_what_cant_be_chosen() {
        let entries = [
            command(false),
            command(true),
            Entry::Separator,
            command(false),
            command(true),
            command(false),
        ];
        assert_eq!(step(&entries, None, true), Some(1));
        assert_eq!(step(&entries, None, false), Some(4));
        assert_eq!(step(&entries, Some(1), true), Some(4));
        assert_eq!(step(&entries, Some(4), false), Some(1));
        // At the ends it stays.
        assert_eq!(step(&entries, Some(4), true), Some(4));
        assert_eq!(step(&entries, Some(1), false), Some(1));
        assert_eq!(step(&[command(false)], None, true), None);
    }
}
