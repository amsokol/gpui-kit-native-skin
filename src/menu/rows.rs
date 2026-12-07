//! Draws an open menu of commands: its panels and rows, and the arrow of GNOME's.

use gpui::base::{ElementExt as _, POPUP_PRIORITY};
use gpui::component::{Icon, IconName, Sizable as _};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, Div, Entity, FocusHandle, MouseButton, MouseDownEvent, PathBuilder, Role,
    SharedString, Stateful, Toggled, Window, anchored, canvas, deferred, div, point, px,
    transparent_black,
};

use super::commands::{
    self, Command, CommandMenu, Entry, Keys, Open, Stop, Submenu, Tick, manners,
};
use super::look::{CommandLook, RadioMark, RowPaint};
use super::place::{Place, TAIL_HEIGHT, TAIL_WIDTH, beside, place, tail};
use super::{keys, panel, row, separator};
use crate::Skin;

/// How tests find the menu, its submenus, its commands and the row that goes back.
pub(crate) const MENU_SELECTOR: &str = "native-skin-menu";
pub(crate) const COMMAND_SELECTOR: &str = "native-skin-command";
pub(crate) const BACK_SELECTOR: &str = "native-skin-back";
pub(crate) const KEYS_SELECTOR: &str = "native-skin-keys";

/// How near the window's edge a menu goes.
const WINDOW_MARGIN: f32 = 8.;

/// How far a submenu of Windows covers its menu.
#[cfg(feature = "windows")]
const OVERLAP: f32 = 4.;

fn overlap(skin: Skin) -> f32 {
    match skin {
        #[cfg(feature = "windows")]
        Skin::Windows => OVERLAP,
        #[cfg(any(feature = "macos", feature = "adwaita"))]
        _ => 0.,
    }
}

/// The columns that a level's rows keep before their labels.
#[derive(Clone, Copy)]
struct Columns {
    tick: bool,
    icon: bool,
}

impl Columns {
    fn of(entries: &[Entry]) -> Self {
        Self {
            tick: entries.iter().any(
                |entry| matches!(entry, Entry::Command(command) if command.tick != Tick::None),
            ),
            icon: entries.iter().any(|entry| match entry {
                Entry::Command(command) => command.icon.is_some(),
                Entry::Submenu(submenu) => submenu.icon.is_some(),
                Entry::Header(_) | Entry::Separator => false,
            }),
        }
    }
}

/// The keys beside a command: as the skin writes them, and as ARIA names them, which a
/// text given ready has no names for.
struct BesideKeys {
    written: SharedString,
    named: Option<SharedString>,
}

/// What the rows of one level are drawn with.
struct Rows<'a> {
    menu: &'a Entity<CommandMenu>,
    focus: &'a FocusHandle,
    open: &'a Open,
    look: &'a CommandLook,
    depth: usize,
    columns: Columns,
}

/// The menu and its submenus, over everything else, while it is open.
pub(crate) fn render(
    menu: &Entity<CommandMenu>,
    look: &CommandLook,
    window: &Window,
    cx: &App,
) -> Vec<AnyElement> {
    let state = menu.read(cx);
    let Some(open) = state.open.as_ref() else {
        return Vec::new();
    };
    let manners = manners(open.skin);
    let deepest = open.levels.len() - 1;
    // A submenu in the menu's place leaves the others undrawn.
    let drawn = if manners.slides {
        deepest..=deepest
    } else {
        0..=deepest
    };
    drawn
        .filter_map(|depth| {
            let entries = open.entries(depth)?;
            let rows = Rows {
                menu,
                focus: &state.focus,
                open,
                look,
                depth,
                columns: Columns::of(&entries),
            };
            let root = depth == 0 || manners.slides;
            let place = if root {
                place(open.skin, open.at)
            } else {
                let above = (depth - 1, open.levels.get(depth)?.row);
                let edge = point(
                    look.menu.padding_x + border(look),
                    look.menu.padding_y + look.menu.row_margin + border(look),
                );
                beside(*open.rows.get(&above)?, edge, overlap(open.skin))
            };
            let list = rows.panel(&entries, root, manners.slides && depth > 0, window);
            let arrow = (manners.slides).then(|| arrow(place, look));
            Some(float(list, arrow, place, depth))
        })
        .collect()
}

fn border(look: &CommandLook) -> f32 {
    if look.menu.border.is_some() { 1. } else { 0. }
}

/// Puts a panel where `place` says, over what the window draws.
fn float(list: Stateful<Div>, arrow: Option<AnyElement>, place: Place, depth: usize) -> AnyElement {
    deferred(
        anchored()
            .attach(place.target, place.corner)
            .anchor(place.anchor)
            .offset(place.offset)
            .snap_to_window_with_margin(px(WINDOW_MARGIN))
            .child(div().relative().child(list).children(arrow)),
    )
    .with_priority(POPUP_PRIORITY + depth)
    .into_any_element()
}

/// The arrow of GNOME's menu, drawn past the panel's edge toward what it opened from.
fn arrow(place: Place, look: &CommandLook) -> AnyElement {
    let (color, radius) = (look.menu.background, look.menu.radius);
    canvas(
        |_, _, _| {},
        move |panel, (), window, _| {
            let (on_top, x) = tail(place.target, panel, radius);
            let (base, tip) = if on_top {
                (panel.top(), panel.top() - px(TAIL_HEIGHT))
            } else {
                (panel.bottom(), panel.bottom() + px(TAIL_HEIGHT))
            };
            let half = px(TAIL_WIDTH / 2.);
            let mut path = PathBuilder::fill();
            path.move_to(point(x - half, base));
            path.line_to(point(x, tip));
            path.line_to(point(x + half, base));
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

impl Rows<'_> {
    /// The panel of one level, with a row that goes back if the level took the menu's
    /// place. The panel of the menu itself has the focus and closes it.
    fn panel(&self, entries: &[Entry], root: bool, back: bool, window: &Window) -> Stateful<Div> {
        let depth = self.depth;
        let menu = self.menu.clone();
        let mut list = panel(("commands", depth), &self.look.menu, px(0.))
            .debug_selector(|| {
                if root {
                    MENU_SELECTOR.to_owned()
                } else {
                    format!("{MENU_SELECTOR}-{depth}")
                }
            })
            .role(Role::Menu)
            .occlude()
            .on_mouse_down(MouseButton::Left, keep)
            .on_mouse_down(MouseButton::Right, keep)
            .on_prepaint({
                let menu = menu.clone();
                move |bounds, _, cx| {
                    menu.update(cx, |menu, _| {
                        if let Some(open) = menu.open.as_mut() {
                            open.panels.insert(depth, bounds);
                        }
                    });
                }
            });
        if root {
            list = list
                .track_focus(self.focus)
                .on_mouse_down_out(move |event, window, cx| {
                    // A press on a submenu is no press outside, nor is one on the button
                    // the menu hangs from, which closes it itself.
                    let inside = menu
                        .read(cx)
                        .open
                        .as_ref()
                        .is_some_and(|open| open.covers(event.position));
                    if !inside {
                        commands::close(&menu, window, cx);
                    }
                });
        }
        list.children(back.then(|| self.back_row()))
            .children(
                entries
                    .iter()
                    .enumerate()
                    .map(|(index, entry)| match entry {
                        Entry::Command(command) => self.command(index, command, window),
                        Entry::Submenu(submenu) => self.submenu(index, submenu),
                        Entry::Header(title) => self.header(title.clone()),
                        Entry::Separator => separator(&self.look.menu).into_any_element(),
                    }),
            )
    }

    fn header(&self, title: SharedString) -> AnyElement {
        let header = self.look.header;
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(header.height))
            .px(px(header.padding))
            .when_some(header.text_size, |this, size| this.text_size(px(size)))
            .font_weight(header.text_weight)
            .text_color(header.color)
            .child(title)
            .into_any_element()
    }

    fn paint(&self, stop: Stop, enabled: bool, expanded: bool) -> RowPaint {
        let menu = &self.look.menu;
        if !enabled {
            RowPaint {
                background: transparent_black(),
                foreground: menu.disabled,
            }
        } else if self.open.highlighted(self.depth) == Some(stop) {
            // A row whose submenu has the pointer rests in a fainter fill.
            if expanded && self.open.highlighted(self.depth + 1).is_some() {
                self.look.open
            } else {
                menu.highlighted
            }
        } else if expanded {
            self.look.open
        } else {
            menu.row
        }
    }

    /// A row with its hover and click, before what it shows.
    fn line(&self, stop: Stop, paint: RowPaint, enabled: bool) -> Stateful<Div> {
        let depth = self.depth;
        let id: SharedString = match stop {
            Stop::Back => "back".into(),
            Stop::Row(index) => format!("command-{depth}-{index}").into(),
        };
        let (over, clicked) = (self.menu.clone(), self.menu.clone());
        row(id, &self.look.menu, paint)
            .gap_0()
            .my(px(self.look.menu.row_margin))
            .when(
                self.open.highlighted(depth) == Some(stop),
                StatefulInteractiveElement::aria_active_descendant,
            )
            .when(enabled, |this| {
                this.on_hover(move |hovered, window, cx| {
                    commands::hovered(&over, depth, stop, *hovered, window, cx);
                })
                .on_click(move |_, window, cx| {
                    commands::activate(&clicked, depth, stop, false, window, cx);
                })
            })
    }

    /// The columns before a label: the check or dot, and the icon.
    fn start(
        &self,
        this: Stateful<Div>,
        tick: Tick,
        icon: Option<&IconName>,
        paint: RowPaint,
        enabled: bool,
    ) -> Stateful<Div> {
        let look = self.look;
        let resting = paint == look.menu.row && enabled;
        let this = this.when(self.columns.tick, |this| {
            let color = look.tick_color.filter(|_| resting);
            this.pl(px(look.tick_padding)).child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(px(look.tick_width))
                    .mr(px(look.tick_gap))
                    .when_some(color, Styled::text_color)
                    .children(mark(look, tick, color.unwrap_or(paint.foreground))),
            )
        });
        this.when(self.columns.icon, |this| {
            this.child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .w(px(look.icon_size))
                    .mr(px(look.icon_gap))
                    .children(
                        icon.map(|icon| Icon::new(icon.clone()).with_size(px(look.icon_size))),
                    ),
            )
        })
    }

    fn command(&self, index: usize, command: &Command, window: &Window) -> AnyElement {
        let depth = self.depth;
        let look = &self.look.menu;
        let enabled = command.enabled;
        let stop = Stop::Row(index);
        let paint = self.paint(stop, enabled, false);
        let keys = self.keys(command, window);
        let highlighted = self.open.highlighted(depth) == Some(stop);
        let keys_color = if !enabled {
            look.disabled
        } else if highlighted && look.highlighted.foreground != look.row.foreground {
            // On the Mac's accent the keys are written as the label.
            look.highlighted.foreground
        } else {
            look.shortcut
        };
        let (role, toggled) = match command.tick {
            Tick::None => (Role::MenuItem, None),
            Tick::Check(on) => (Role::MenuItemCheckBox, Some(on)),
            Tick::Radio(on) => (Role::MenuItemRadio, Some(on)),
        };
        let line = self
            .line(stop, paint, enabled)
            .debug_selector(|| selector(depth, index))
            .role(role)
            .aria_label(command.label.clone())
            .when_some(toggled, |this, on| {
                this.aria_toggled(if on { Toggled::True } else { Toggled::False })
            })
            .when_some(
                keys.as_ref().and_then(|keys| keys.named.clone()),
                StatefulInteractiveElement::aria_keyshortcuts,
            );
        self.start(line, command.tick, command.icon.as_ref(), paint, enabled)
            .child(div().flex_1().child(command.label.clone()))
            .children(keys.map(|BesideKeys { written, .. }| {
                div()
                    .debug_selector(|| format!("{KEYS_SELECTOR}-{index}"))
                    .pl(px(look.shortcut_gap))
                    .text_size(px(look.shortcut_size))
                    .text_color(keys_color)
                    .child(written)
            }))
            .into_any_element()
    }

    fn keys(&self, command: &Command, window: &Window) -> Option<BesideKeys> {
        match &command.keys {
            Keys::Unwritten => None,
            Keys::Written(written) => Some(BesideKeys {
                written: written.clone(),
                named: None,
            }),
            Keys::Bound => {
                let action = command.action.as_deref()?;
                // As bound where the command will be done.
                window
                    .highest_precedence_binding_for_action_in(action, &self.open.owner)
                    .or_else(|| window.highest_precedence_binding_for_action(action))
                    .map(|binding| BesideKeys {
                        written: keys::written(self.open.skin, binding.keystrokes()).into(),
                        named: Some(keys::aria(binding.keystrokes()).into()),
                    })
            }
        }
    }

    fn submenu(&self, index: usize, submenu: &Submenu) -> AnyElement {
        let depth = self.depth;
        let enabled = submenu.enabled;
        let stop = Stop::Row(index);
        let expanded = self.open.is_expanded(depth, index);
        let paint = self.paint(stop, enabled, expanded);
        let menu = self.menu.clone();
        let line = self
            .line(stop, paint, enabled)
            .debug_selector(|| selector(depth, index))
            .role(Role::MenuItem)
            .aria_label(submenu.label.clone())
            .aria_expanded(expanded)
            .on_prepaint(move |bounds, _, cx| {
                menu.update(cx, |menu, _| {
                    if let Some(open) = menu.open.as_mut() {
                        open.rows.insert((depth, index), bounds);
                    }
                });
            });
        let look = self.look;
        let resting = paint == look.menu.row && enabled;
        self.start(line, Tick::None, submenu.icon.as_ref(), paint, enabled)
            .child(div().flex_1().child(submenu.label.clone()))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .ml(px(look.chevron_gap))
                    .mr(px(-look.chevron_nudge))
                    .when_some(look.chevron_color.filter(|_| resting), Styled::text_color)
                    .child(Icon::new(IconName::ChevronRight).with_size(px(look.chevron_size))),
            )
            .into_any_element()
    }

    /// The row of GNOME that goes back, with the submenu's name in its middle.
    fn back_row(&self) -> AnyElement {
        let look = self.look;
        let paint = self.paint(Stop::Back, true, false);
        let title = self.open.title(self.depth).unwrap_or_default();
        let chevron = || {
            div()
                .flex()
                .flex_none()
                .items_center()
                .w(px(look.chevron_size))
        };
        self.line(Stop::Back, paint, true)
            .debug_selector(|| BACK_SELECTOR.to_owned())
            .role(Role::MenuItem)
            .aria_label(title.clone())
            .pl(px(look.menu.row_padding - look.chevron_nudge))
            .child(
                chevron()
                    .when_some(look.chevron_color, Styled::text_color)
                    .child(Icon::new(IconName::ChevronLeft).with_size(px(look.chevron_size))),
            )
            .child(div().flex_1().flex().justify_center().child(title))
            // As wide as the arrow, so that the name is in the middle.
            .child(chevron())
            .into_any_element()
    }
}

/// The check or dot of a command that has one.
fn mark(look: &CommandLook, tick: Tick, color: gpui::Hsla) -> Option<AnyElement> {
    let check = || {
        Icon::new(IconName::Check)
            .with_size(px(look.tick_size))
            .into_any_element()
    };
    match (tick, look.radio) {
        (Tick::None | Tick::Check(false), _)
        | (Tick::Radio(false), RadioMark::Check | RadioMark::Dot(_)) => None,
        (Tick::Check(true), _) | (Tick::Radio(true), RadioMark::Check) => Some(check()),
        (Tick::Radio(true), RadioMark::Dot(size)) => Some(dot(size, color).into_any_element()),
        (
            Tick::Radio(on),
            RadioMark::Ring {
                size,
                dot: inner,
                color: ring,
            },
        ) => Some(
            div()
                .flex()
                .items_center()
                .justify_center()
                .size(px(size))
                .rounded_full()
                .border_1()
                .border_color(ring)
                .children(on.then(|| dot(inner, color)))
                .into_any_element(),
        ),
    }
}

fn dot(size: f32, color: gpui::Hsla) -> Div {
    div().size(px(size)).rounded_full().bg(color)
}

fn selector(depth: usize, index: usize) -> String {
    if depth == 0 {
        format!("{COMMAND_SELECTOR}-{index}")
    } else {
        format!("{COMMAND_SELECTOR}-{depth}-{index}")
    }
}

/// A press on the menu: it keeps the focus, and what is under it gets nothing.
fn keep(_: &MouseDownEvent, window: &mut Window, cx: &mut App) {
    window.prevent_default();
    cx.stop_propagation();
}
