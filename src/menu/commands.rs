//! A menu of commands and its submenus: what it keeps, and how the keyboard and the
//! pointer move in it, open it and close it. `gpui::base` has no menu, so this behavior
//! is the library's own. `rows` draws it.

use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

use gpui::base::{DeferredPopover, GlobalState};
use gpui::component::IconName;
use gpui::{
    Action, App, Bounds, Context, Entity, FocusHandle, Keystroke, Pixels, Point, SharedString,
    Subscription, Task, Window,
};

use super::place::At;
use crate::Skin;

/// What a command calls when it is chosen.
pub(crate) type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;

/// What a bar calls to go to a neighbor of the menu, after it if true, and a button to
/// open its menu, by the keyboard if true.
pub(crate) type OnFlag = Rc<dyn Fn(bool, &mut Window, &mut App)>;

/// What stands before a command's label to say it is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Tick {
    /// The command only does something.
    None,
    /// On or off by itself.
    Check(bool),
    /// One of a group.
    Radio(bool),
}

/// What is written after a command's label.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Keys {
    /// Nothing.
    Unwritten,
    /// This text.
    Written(SharedString),
    /// The keys bound to the command's action, if any are.
    Bound,
}

/// A command: what it is called and shows, and what it does.
pub(crate) struct Command {
    pub(crate) label: SharedString,
    pub(crate) icon: Option<IconName>,
    pub(crate) tick: Tick,
    pub(crate) keys: Keys,
    pub(crate) enabled: bool,
    pub(crate) action: Option<Box<dyn Action>>,
    pub(crate) on_click: Option<OnClick>,
}

/// A row that opens another menu.
pub(crate) struct Submenu {
    pub(crate) label: SharedString,
    pub(crate) icon: Option<IconName>,
    pub(crate) enabled: bool,
    pub(crate) entries: Rc<[Entry]>,
}

/// One line of a menu.
pub(crate) enum Entry {
    Command(Command),
    Submenu(Submenu),
    /// The title of the commands after it.
    Header(SharedString),
    Separator,
}

impl Entry {
    /// Whether the pointer and the keyboard can be on this line.
    fn can_be_chosen(&self) -> bool {
        match self {
            Self::Command(command) => command.enabled,
            Self::Submenu(submenu) => submenu.enabled,
            Self::Header(_) | Self::Separator => false,
        }
    }

    fn submenu(&self) -> Option<&Submenu> {
        match self {
            Self::Submenu(submenu) if submenu.enabled => Some(submenu),
            _ => None,
        }
    }
}

/// A row the keyboard and the pointer can be on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stop {
    /// The row that goes back from a submenu that took the menu's place.
    Back,
    /// The line at this index.
    Row(usize),
}

/// The ways submenus and keys go in a system.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Manners {
    /// A submenu takes the menu's place, as in GNOME, and does not open beside it.
    pub(crate) slides: bool,
    /// How long the pointer rests before a submenu opens, and before one closes.
    pub(crate) delays: Option<(Duration, Duration)>,
    /// Escape closes a submenu alone, not the whole menu.
    pub(crate) escape_goes_back: bool,
}

pub(crate) fn manners(skin: Skin) -> Manners {
    let millis = Duration::from_millis;
    match skin {
        // The delay of closing stands for the Mac's tolerance of a pointer that heads
        // for the submenu.
        #[cfg(feature = "macos")]
        Skin::Mac => Manners {
            slides: false,
            delays: Some((Duration::ZERO, millis(300))),
            escape_goes_back: false,
        },
        // WinUI's `DefaultMenuShowDelay`, which it also closes by.
        #[cfg(feature = "windows")]
        Skin::Windows => Manners {
            slides: false,
            delays: Some((millis(400), millis(400))),
            escape_goes_back: true,
        },
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => Manners {
            slides: true,
            delays: None,
            escape_goes_back: false,
        },
    }
}

/// What the menu of a bar does past its ends.
#[derive(Clone)]
pub(crate) struct Ends {
    /// Left or Right with nowhere to go in the menu: to the neighbor, after it if true.
    pub(crate) step: OnFlag,
    /// Escape has closed the whole menu.
    pub(crate) escaped: OnClick,
}

/// The menu itself, or one of its open submenus.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Level {
    /// The line of the level above that opened this one; the menu itself has none.
    pub(crate) row: usize,
    pub(crate) highlighted: Option<Stop>,
}

pub(crate) struct Open {
    pub(crate) at: At,
    pub(crate) skin: Skin,
    entries: Rc<[Entry]>,
    /// The menu and the submenus open from it, each from the one before.
    pub(crate) levels: Vec<Level>,
    /// The level the keyboard is in.
    active: usize,
    /// What had the focus, which gets it back and then the command chosen.
    pub(crate) owner: FocusHandle,
    ends: Option<Ends>,
    /// Where the rows that open submenus were drawn, by level and line.
    pub(crate) rows: HashMap<(usize, usize), Bounds<Pixels>>,
    /// Where each panel was drawn, by level.
    pub(crate) panels: HashMap<usize, Bounds<Pixels>>,
    /// Held while the menu is up, which tells Base that a popup is.
    _popover: DeferredPopover,
}

impl Open {
    /// Whether a press at `position` is on the menu: on a panel that is drawn, or on
    /// the button the menu hangs from, which closes it itself.
    pub(crate) fn covers(&self, position: Point<Pixels>) -> bool {
        let slides = manners(self.skin).slides;
        let deepest = self.levels.len() - 1;
        self.panels
            .iter()
            // A panel that a submenu took the place of is gone.
            .any(|(depth, panel)| (!slides || *depth == deepest) && panel.contains(&position))
            || matches!(self.at, At::Control(button) if button.contains(&position))
    }

    /// The lines of the level at `depth`.
    pub(crate) fn entries(&self, depth: usize) -> Option<Rc<[Entry]>> {
        let mut entries = self.entries.clone();
        for level in self.levels.get(1..=depth)? {
            let next = entries.get(level.row)?.submenu()?.entries.clone();
            entries = next;
        }
        Some(entries)
    }

    /// The label of the row that opened the level at `depth`.
    pub(crate) fn title(&self, depth: usize) -> Option<SharedString> {
        let above = self.entries(depth.checked_sub(1)?)?;
        let row = self.levels.get(depth)?.row;
        above
            .get(row)?
            .submenu()
            .map(|submenu| submenu.label.clone())
    }

    fn stops(&self, depth: usize) -> Vec<Stop> {
        let Some(entries) = self.entries(depth) else {
            return Vec::new();
        };
        let back = depth > 0 && manners(self.skin).slides;
        back.then_some(Stop::Back)
            .into_iter()
            .chain(
                entries
                    .iter()
                    .enumerate()
                    .filter(|(_, entry)| entry.can_be_chosen())
                    .map(|(index, _)| Stop::Row(index)),
            )
            .collect()
    }

    pub(crate) fn highlighted(&self, depth: usize) -> Option<Stop> {
        self.levels.get(depth).and_then(|level| level.highlighted)
    }

    fn set_highlighted(&mut self, depth: usize, stop: Option<Stop>) {
        if let Some(level) = self.levels.get_mut(depth) {
            level.highlighted = stop;
        }
    }

    /// Whether the line `row` of the level at `depth` has its submenu open.
    pub(crate) fn is_expanded(&self, depth: usize, row: usize) -> bool {
        self.levels
            .get(depth + 1)
            .is_some_and(|level| level.row == row)
    }

    /// Closes the submenus below the level at `depth`.
    fn truncate(&mut self, depth: usize) {
        self.levels.truncate(depth + 1);
        self.panels.retain(|level, _| *level <= depth);
        self.active = self.active.min(depth);
    }

    /// Opens the submenu of the line `row` of the level at `depth`. By the keyboard its
    /// first row is highlighted, and the keyboard goes into it.
    fn expand(&mut self, depth: usize, row: usize, by_keyboard: bool) {
        let can = self
            .entries(depth)
            .is_some_and(|entries| entries.get(row).and_then(Entry::submenu).is_some());
        if !can {
            return;
        }
        if !self.is_expanded(depth, row) {
            self.truncate(depth);
            self.levels.push(Level {
                row,
                highlighted: None,
            });
        }
        self.set_highlighted(depth, Some(Stop::Row(row)));
        if by_keyboard {
            let first = self.stops(depth + 1).first().copied();
            self.set_highlighted(depth + 1, first);
        }
        // One that took the menu's place is where the keyboard is, however it opened.
        self.active = if by_keyboard || manners(self.skin).slides {
            depth + 1
        } else {
            depth
        };
    }

    /// Closes the submenu the keyboard is in, back to the row it came from.
    fn go_back(&mut self, depth: usize) {
        let Some(above) = depth.checked_sub(1) else {
            return;
        };
        let row = self.levels.get(depth).map(|level| level.row);
        self.truncate(above);
        self.active = above;
        self.set_highlighted(above, row.map(Stop::Row));
    }

    /// Takes the application's new lines, and closes what they no longer have.
    fn replace(&mut self, entries: Rc<[Entry]>) {
        self.entries = entries;
        while self.levels.len() > 1 && self.entries(self.levels.len() - 1).is_none() {
            self.truncate(self.levels.len() - 2);
        }
    }
}

/// What a menu keeps between two frames.
pub(crate) struct CommandMenu {
    pub(crate) open: Option<Open>,
    pub(crate) focus: FocusHandle,
    /// Where the control that opens the menu was drawn last.
    pub(crate) control: Bounds<Pixels>,
    /// The submenu about to open or close after the pointer rests.
    pending: Option<Task<()>>,
    _blur: Subscription,
    _keys: Subscription,
}

impl CommandMenu {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        // The focus moving elsewhere closes the menu.
        let blur = cx.on_blur(&focus, window, |menu, _, cx| {
            menu.open = None;
            menu.pending = None;
            cx.notify();
        });
        // Read before any key binding: the menu is drawn inside what has the bindings of
        // its own, such as a window's for Tab.
        let menu = cx.weak_entity();
        let keys = cx.intercept_keystrokes(move |event, window, cx| {
            if let Some(menu) = menu.upgrade() {
                let state = menu.read(cx);
                if state.open.is_some()
                    && state.focus.is_focused(window)
                    && key(&menu, &event.keystroke, window, cx)
                {
                    cx.stop_propagation();
                }
            }
        });
        Self {
            open: None,
            focus,
            control: Bounds::default(),
            pending: None,
            _blur: blur,
            _keys: keys,
        }
    }

    pub(crate) fn is_open(&self) -> bool {
        self.open.is_some()
    }
}

/// What a key does in an open menu. Returns whether it did anything.
fn key(menu: &Entity<CommandMenu>, stroke: &Keystroke, window: &mut Window, cx: &mut App) -> bool {
    let held = stroke.modifiers;
    if held.control || held.alt || held.platform {
        return false;
    }
    let key = stroke.key.as_str();
    let Some(open) = menu.read(cx).open.as_ref() else {
        return false;
    };
    let depth = open.active;
    let highlighted = open.highlighted(depth);
    let stops = open.stops(depth);
    let levels = open.levels.len();
    let manners = manners(open.skin);
    let ends = open.ends.clone();
    // The line of a submenu under the highlight.
    let submenu = match highlighted {
        Some(Stop::Row(row)) => open
            .entries(depth)
            .is_some_and(|entries| entries.get(row).and_then(Entry::submenu).is_some())
            .then_some(row),
        _ => None,
    };
    match key {
        "down" => walk(menu, depth, step(&stops, highlighted, true), cx),
        "up" => walk(menu, depth, step(&stops, highlighted, false), cx),
        "home" => walk(menu, depth, stops.first().copied(), cx),
        "end" => walk(menu, depth, stops.last().copied(), cx),
        "enter" | "space" => {
            if let Some(stop) = highlighted {
                activate(menu, depth, stop, true, window, cx);
            }
        }
        "right" => {
            if let Some(row) = submenu {
                change(menu, cx, |open| open.expand(depth, row, true));
            } else if let Some(ends) = ends {
                (ends.step)(true, window, cx);
            }
        }
        "left" => {
            if depth == 0 {
                if let Some(ends) = ends {
                    (ends.step)(false, window, cx);
                }
            // A submenu in the menu's place is left by its row that goes back.
            } else if !manners.slides || highlighted == Some(Stop::Back) {
                change(menu, cx, |open| open.go_back(depth));
            }
        }
        "escape" => {
            if manners.escape_goes_back && levels > 1 {
                change(menu, cx, |open| open.go_back(levels - 1));
            } else {
                close(menu, window, cx);
                if let Some(ends) = ends {
                    (ends.escaped)(window, cx);
                }
            }
        }
        "tab" => close(menu, window, cx),
        _ => return false,
    }
    true
}

/// The row after `from`, or before it; `from` itself at the end. Without `from`, the
/// first or the last.
fn step(stops: &[Stop], from: Option<Stop>, down: bool) -> Option<Stop> {
    let at = from.and_then(|from| stops.iter().position(|stop| *stop == from));
    let next = match (at, down) {
        (None, true) => Some(0),
        (None, false) => stops.len().checked_sub(1),
        (Some(at), true) => Some((at + 1).min(stops.len().saturating_sub(1))),
        (Some(at), false) => Some(at.saturating_sub(1)),
    };
    next.and_then(|next| stops.get(next)).copied().or(from)
}

/// Changes what is open, which cancels what the pointer had set going.
fn change(menu: &Entity<CommandMenu>, cx: &mut App, change: impl FnOnce(&mut Open)) {
    menu.update(cx, |menu, cx| {
        menu.pending = None;
        if let Some(open) = menu.open.as_mut() {
            change(open);
            cx.notify();
        }
    });
}

/// The keyboard moves to `stop`, and submenus open below close.
fn walk(menu: &Entity<CommandMenu>, depth: usize, stop: Option<Stop>, cx: &mut App) {
    change(menu, cx, |open| {
        open.truncate(depth);
        open.set_highlighted(depth, stop);
    });
}

/// Does what the row `stop` of the level at `depth` is for.
pub(crate) fn activate(
    menu: &Entity<CommandMenu>,
    depth: usize,
    stop: Stop,
    by_keyboard: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let row = match stop {
        Stop::Back => {
            change(menu, cx, |open| {
                open.go_back(depth);
                if !by_keyboard {
                    open.set_highlighted(depth.saturating_sub(1), None);
                }
            });
            return;
        }
        Stop::Row(row) => row,
    };
    let entries = menu
        .read(cx)
        .open
        .as_ref()
        .and_then(|open| open.entries(depth));
    match entries.as_ref().and_then(|entries| entries.get(row)) {
        Some(Entry::Submenu(_)) => change(menu, cx, |open| open.expand(depth, row, by_keyboard)),
        Some(Entry::Command(command)) if command.enabled => {
            let on_click = command.on_click.clone();
            let action = command.action.as_ref().map(|action| action.boxed_clone());
            close(menu, window, cx);
            if let Some(on_click) = on_click {
                on_click(window, cx);
            }
            if let Some(action) = action {
                window.dispatch_action(action, cx);
            }
        }
        _ => {}
    }
}

/// The pointer came onto the row `stop` of the level at `depth`, or left it.
pub(crate) fn hovered(
    menu: &Entity<CommandMenu>,
    depth: usize,
    stop: Stop,
    over: bool,
    window: &mut Window,
    cx: &mut App,
) {
    menu.update(cx, |menu, cx| {
        let Some(open) = menu.open.as_mut() else {
            return;
        };
        let row = match stop {
            Stop::Row(row) => Some(row),
            Stop::Back => None,
        };
        let expanded = row.is_some_and(|row| open.is_expanded(depth, row));
        if !over {
            // The pointer leaving a row takes its highlight, unless another has it. A row
            // with its submenu open keeps it.
            if open.highlighted(depth) == Some(stop) && !expanded {
                open.set_highlighted(depth, None);
                cx.notify();
            }
            return;
        }
        open.set_highlighted(depth, Some(stop));
        open.active = depth;
        // The way to this level is by the rows that opened it.
        for above in 0..depth {
            let opened = open.levels.get(above + 1).map(|level| Stop::Row(level.row));
            open.set_highlighted(above, opened);
        }
        cx.notify();
        menu.pending = None;
        let manners = manners(open.skin);
        let Some((opening, closing)) = manners.delays else {
            return;
        };
        if expanded {
            return;
        }
        let submenu = row.filter(|row| {
            open.entries(depth)
                .is_some_and(|entries| entries.get(*row).and_then(Entry::submenu).is_some())
        });
        let others_open = open.levels.len() > depth + 1;
        if submenu.is_none() && !others_open {
            return;
        }
        let delay = if others_open { closing } else { opening };
        if delay.is_zero() {
            if let Some(row) = submenu {
                open.expand(depth, row, false);
            }
            return;
        }
        menu.pending = Some(cx.spawn_in(window, async move |menu, cx| {
            cx.background_executor().timer(delay).await;
            // The menu may be gone by now.
            menu.update(cx, |menu, cx| {
                let Some(open) = menu.open.as_mut() else {
                    return;
                };
                if open.highlighted(depth) != Some(stop) {
                    return;
                }
                open.truncate(depth);
                if let Some(row) = submenu {
                    open.expand(depth, row, false);
                }
                cx.notify();
            })
            .ok();
        }));
    });
}

/// What a menu opens with.
pub(crate) struct Opening {
    pub(crate) entries: Rc<[Entry]>,
    pub(crate) at: At,
    /// What gets the focus back, and the command chosen.
    pub(crate) owner: FocusHandle,
    pub(crate) skin: Skin,
    /// The keyboard opened it, so its first row is highlighted.
    pub(crate) by_keyboard: bool,
    /// For the menu of a bar.
    pub(crate) ends: Option<Ends>,
}

/// Opens the menu, and gives it the focus. A menu with no lines does not open.
pub(crate) fn open(
    menu: &Entity<CommandMenu>,
    opening: Opening,
    window: &mut Window,
    cx: &mut App,
) {
    let Opening {
        entries,
        at,
        owner,
        skin,
        by_keyboard,
        ends,
    } = opening;
    if entries.is_empty() {
        return;
    }
    let popover = GlobalState::register_deferred_popover(cx);
    let focus = menu.update(cx, |menu, cx| {
        let mut open = Open {
            at,
            skin,
            entries,
            levels: vec![Level {
                row: 0,
                highlighted: None,
            }],
            active: 0,
            owner,
            ends,
            rows: HashMap::new(),
            panels: HashMap::new(),
            _popover: popover,
        };
        if by_keyboard {
            let first = open.stops(0).first().copied();
            open.set_highlighted(0, first);
        }
        menu.open = Some(open);
        menu.pending = None;
        cx.notify();
        menu.focus.clone()
    });
    focus.focus(window, cx);
}

/// Gives an open menu the lines the application has now.
pub(crate) fn refresh(menu: &Entity<CommandMenu>, entries: &Rc<[Entry]>, cx: &mut App) {
    menu.update(cx, |menu, _| {
        if let Some(open) = menu.open.as_mut() {
            open.replace(entries.clone());
        }
    });
}

/// Closes the menu and gives the focus back.
pub(crate) fn close(menu: &Entity<CommandMenu>, window: &mut Window, cx: &mut App) {
    let owner = menu.update(cx, |menu, cx| {
        cx.notify();
        menu.pending = None;
        menu.open.take().map(|open| open.owner)
    });
    if let Some(owner) = owner {
        owner.focus(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use gpui::base::input::Copy;

    use super::{Command, Entry, Keys, Stop, Tick, manners, step};
    use crate::Skin;

    fn command(enabled: bool) -> Entry {
        Entry::Command(Command {
            label: "Copy".into(),
            icon: None,
            tick: Tick::None,
            keys: Keys::Unwritten,
            enabled,
            action: Some(Box::new(Copy)),
            on_click: None,
        })
    }

    #[test]
    fn headers_lines_and_what_cant_be_done_are_no_stops() {
        let lines = [
            command(false),
            command(true),
            Entry::Separator,
            Entry::Header("More".into()),
        ];
        let can: Vec<bool> = lines.iter().map(Entry::can_be_chosen).collect();
        assert_eq!(can, [false, true, false, false]);
    }

    #[test]
    fn the_keyboard_walks_the_stops_and_stays_at_the_ends() {
        let stops = [Stop::Back, Stop::Row(1), Stop::Row(4)];
        assert_eq!(step(&stops, None, true), Some(Stop::Back));
        assert_eq!(step(&stops, None, false), Some(Stop::Row(4)));
        assert_eq!(step(&stops, Some(Stop::Back), true), Some(Stop::Row(1)));
        assert_eq!(step(&stops, Some(Stop::Row(4)), false), Some(Stop::Row(1)));
        assert_eq!(step(&stops, Some(Stop::Row(4)), true), Some(Stop::Row(4)));
        assert_eq!(step(&stops, Some(Stop::Back), false), Some(Stop::Back));
        assert_eq!(step(&[], None, true), None);
    }

    #[test]
    fn each_system_has_its_ways_with_submenus() {
        assert!(manners(Skin::Adwaita).slides);
        assert!(!manners(Skin::Mac).slides);
        assert!(manners(Skin::Windows).escape_goes_back);
        assert!(!manners(Skin::Mac).escape_goes_back);
        assert!(manners(Skin::Adwaita).delays.is_none());
    }
}
