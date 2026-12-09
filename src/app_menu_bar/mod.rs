//! The application's menu in a window: the bar of Windows and the button of GNOME. The
//! menus are those given to `cx.set_menus`; `menu` is the menu that opens, and this
//! module draws what opens it, moves between the bar's menus and listens for Alt and F10.

mod entries;
mod look;
#[cfg(test)]
mod tests;

use std::collections::HashMap;
use std::rc::Rc;

use gpui::base::{Button as BaseButton, ElementExt as _};
use gpui::component::IconName;
use gpui::prelude::*;
use gpui::{
    Action, AnyElement, App, Bounds, Context, ElementId, Empty, Entity, FocusHandle, KeyDownEvent,
    KeystrokeEvent, MouseButton, MouseDownEvent, OwnedMenu, Pixels, Role, SharedString,
    StyleRefinement, Subscription, WeakEntity, Window, canvas, div, px,
};

use self::entries::can_open;
use self::look::{BarLook, ButtonLook, Drawn, drawn};
use crate::Skin;
use crate::button::{Face, ring_shown};
use crate::draw::{focus_rings, palette};
use crate::menu::commands::{self, CommandMenu, Ends, Entry, Opening};
use crate::menu::look::commands_look;
use crate::menu::place::At;
use crate::menu::rows;
use crate::menu_button;
use crate::modal;
use crate::skin::text_size;

/// How tests find the bar's names, by their order, and GNOME's button.
const TITLE_SELECTOR: &str = "native-skin-app-menu-title";
const BUTTON_SELECTOR: &str = "native-skin-app-menu-button";

/// What GNOME's button is called.
const MAIN_MENU: &str = "Main Menu";

/// The application's menu, the one given to `cx.set_menus`, for a window's title bar.
///
/// In Windows it is a menu bar, in GNOME a button with all the menus under it, and with
/// the Mac skin nothing: the Mac shows the menu at the top of the screen. Without menus it
/// shows nothing in any skin.
///
/// A command is sent from what had the focus as the menu opened, and one that nothing
/// there or in the whole application handles can't be chosen, as on the Mac. In Windows a
/// press of Alt alone or F10 goes to the bar, and in GNOME F10 opens the menu, unless the
/// application takes those keys itself.
///
/// The menus are read as the window draws. After a second `cx.set_menus`, for a new check
/// or a command turned off, call `cx.refresh_windows()`.
///
/// [`Styled`] methods apply on top of the skin's look.
///
/// ```
/// use gpui::{App, Menu, MenuItem, actions};
/// use gpui_kit_native_skin::AppMenuBar;
///
/// actions!(app, [NewWindow]);
///
/// # fn menus(cx: &mut App) -> AppMenuBar {
/// cx.set_menus([Menu::new("File").items([MenuItem::action("New Window", NewWindow)])]);
/// AppMenuBar::new("app-menu")
/// # }
/// ```
#[derive(IntoElement)]
pub struct AppMenuBar {
    id: ElementId,
    skin: Option<Skin>,
    accessibility_label: Option<SharedString>,
    style: StyleRefinement,
}

impl AppMenuBar {
    /// The application's menu, with this id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            skin: None,
            accessibility_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Gives the bar and its menus a skin of their own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the name a screen reader announces. GNOME's button is called "Main Menu",
    /// which is also its tooltip.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for AppMenuBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the bar keeps between two frames.
struct Bar {
    menu: Entity<CommandMenu>,
    /// The bar's own focus, while the keyboard is on its names; GNOME's button has it.
    focus: FocusHandle,
    skin: Skin,
    /// The name whose menu is open, or that the keyboard is on.
    current: usize,
    /// Where each name was drawn; GNOME's button is the first.
    names: HashMap<usize, Bounds<Pixels>>,
    /// Whether the keyboard is on the names.
    keyboard: bool,
    /// What had the focus before the keyboard came to the names.
    from: Option<FocusHandle>,
    /// The open menu was opened from the names by the keyboard: Escape goes back there.
    returns: bool,
    /// A click with Alt held, after which the release of Alt is not the menu's key.
    alt_click: bool,
    _keys: Subscription,
    _activation: Subscription,
}

impl Bar {
    fn new(
        menu: Entity<CommandMenu>,
        skin: Skin,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let bar = cx.weak_entity();
        let here = window.window_handle().window_id();
        // Heard after the bindings and the elements, which may take the keys first. Not
        // the context's own, which would call with the bar already borrowed.
        let keys = App::observe_keystrokes(cx, move |event, window, cx| {
            if window.window_handle().window_id() == here
                && let Some(bar) = bar.upgrade()
            {
                pressed_for_menu(&bar, event, window, cx);
            }
        });
        // Another window taking over ends the keyboard's visit to the names.
        let activation = cx.observe_window_activation(window, |bar, window, cx| {
            if !window.is_window_active() && bar.has_keyboard(window) {
                bar.leave(window, cx);
            }
        });
        Self {
            menu,
            focus: cx.focus_handle(),
            skin,
            current: 0,
            names: HashMap::new(),
            keyboard: false,
            from: None,
            returns: false,
            alt_click: false,
            _keys: keys,
            _activation: activation,
        }
    }

    /// The keyboard leaves the names for what had it before.
    fn leave(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.keyboard = false;
        match self.from.take() {
            Some(from) => from.focus(window, cx),
            None => window.blur(cx),
        }
        cx.notify();
    }

    /// Whether the keyboard is on the names now.
    fn has_keyboard(&self, window: &Window) -> bool {
        self.keyboard && self.focus.is_focused(window)
    }
}

fn menus(cx: &App) -> Vec<OwnedMenu> {
    cx.get_menus().unwrap_or_default()
}

/// Another name than `from` that can be opened, after it or before it, round the ends.
fn neighbor(open: &[bool], from: usize, forward: bool) -> Option<usize> {
    let count = open.len();
    (1..count)
        .map(|step| {
            let step = if forward { step } else { count - step };
            (from + step) % count
        })
        .find(|index| open.get(*index) == Some(&true))
}

fn openable(menus: &[OwnedMenu]) -> Vec<bool> {
    menus.iter().map(can_open).collect()
}

/// Alt or F10, if nothing else took them and no dialog is in the way.
fn pressed_for_menu(bar: &Entity<Bar>, event: &KeystrokeEvent, window: &mut Window, cx: &mut App) {
    if event.action.is_some() || event.keystroke.modifiers.modified() || modal::is_open(window, cx)
    {
        return;
    }
    let skin = bar.read(cx).skin;
    let alt = match event.keystroke.key.as_str() {
        "f10" => false,
        "alt" => true,
        _ => return,
    };
    match drawn(skin, palette(cx)) {
        Drawn::Nothing => {}
        // Alt alone is a key of Windows' menu bar, not of GNOME's button.
        Drawn::Button(_) if alt => {}
        Drawn::Button(_) => toggle_for_keys(bar, window, cx),
        Drawn::Bar(_) => {
            let clicked = bar.update(cx, |bar, _| std::mem::take(&mut bar.alt_click));
            if !(alt && clicked) {
                toggle_for_keys(bar, window, cx);
            }
        }
    }
}

/// What Alt or F10 does: closes an open menu, leaves the names, or goes to them; in
/// GNOME it opens the button's menu.
fn toggle_for_keys(bar: &Entity<Bar>, window: &mut Window, cx: &mut App) {
    let (menu, skin, on_names) = {
        let bar = bar.read(cx);
        (bar.menu.clone(), bar.skin, bar.has_keyboard(window))
    };
    if menu.read(cx).is_open() {
        bar.update(cx, |bar, _| bar.keyboard = false);
        commands::close(&menu, window, cx);
    } else if on_names {
        bar.update(cx, |bar, cx| bar.leave(window, cx));
    } else if matches!(drawn(skin, palette(cx)), Drawn::Button(_)) {
        open(bar, 0, true, window, cx);
    } else if let Some(first) = openable(&menus(cx)).iter().position(|open| *open) {
        // The bar's own focus, left over from a menu opened with nothing in focus, is
        // not a place to go back to.
        let own = bar.read(cx).focus.clone();
        let from = window.focused(cx).filter(|focused| *focused != own);
        let focus = bar.update(cx, |bar, cx| {
            bar.current = first;
            bar.keyboard = true;
            bar.from = from;
            cx.notify();
            bar.focus.clone()
        });
        focus.focus(window, cx);
    }
}

/// A key while the keyboard is on the names.
fn key_on_names(bar: &Entity<Bar>, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
    let stroke = &event.keystroke;
    let (on_names, current) = {
        let bar = bar.read(cx);
        (bar.has_keyboard(window), bar.current)
    };
    if !on_names || stroke.modifiers.modified() {
        return;
    }
    match stroke.key.as_str() {
        key @ ("left" | "right") => {
            if let Some(next) = neighbor(&openable(&menus(cx)), current, key == "right") {
                bar.update(cx, |bar, cx| {
                    bar.current = next;
                    cx.notify();
                });
            }
        }
        "down" | "enter" | "space" => open(bar, current, true, window, cx),
        "escape" => bar.update(cx, |bar, cx| bar.leave(window, cx)),
        _ => return,
    }
    cx.stop_propagation();
}

/// The lines of the menu of the name at `index`, with the commands that something from
/// `owner` or the whole application would do.
fn lines(
    skin: Skin,
    menus: &[OwnedMenu],
    index: usize,
    owner: &FocusHandle,
    window: &Window,
    cx: &mut App,
) -> Rc<[Entry]> {
    let button = matches!(drawn(skin, palette(cx)), Drawn::Button(_));
    let mut can = |action: &dyn Action| {
        window.is_action_available_in(action, owner, cx) || cx.is_action_available(action)
    };
    if button {
        entries::in_one(menus, &mut can)
    } else {
        menus
            .get(index)
            .filter(|menu| can_open(menu))
            .map_or_else(|| [].into(), |menu| entries::entries(&menu.items, &mut can))
    }
}

/// Opens the menu of the name at `index`, in place of the one open.
fn open(bar: &Entity<Bar>, index: usize, by_keyboard: bool, window: &mut Window, cx: &mut App) {
    let (menu, focus, skin, name, from, on_names) = {
        let bar = bar.read(cx);
        let on_names = bar.has_keyboard(window);
        let name = bar.names.get(&index).copied().unwrap_or_default();
        let from = bar.from.clone().filter(|_| on_names);
        (
            bar.menu.clone(),
            bar.focus.clone(),
            bar.skin,
            name,
            from,
            on_names,
        )
    };
    let held = menu.read(cx).open.as_ref().map(|open| open.owner.clone());
    // Moving between the menus keeps where the commands go.
    if held.is_none() {
        bar.update(cx, |bar, _| bar.returns = on_names);
    }
    let owner = held.unwrap_or_else(|| {
        let focused = if focus.is_focused(window) {
            from
        } else {
            window.focused(cx)
        };
        focused.unwrap_or_else(|| focus.clone())
    });
    let entries = lines(skin, &menus(cx), index, &owner, window, cx);
    if entries.is_empty() {
        return;
    }
    bar.update(cx, |bar, cx| {
        bar.current = index;
        bar.keyboard = false;
        cx.notify();
    });
    let ends = matches!(drawn(skin, palette(cx)), Drawn::Bar(_)).then(|| ends(bar.downgrade()));
    let opening = Opening {
        entries,
        at: At::Control(name),
        owner,
        skin,
        by_keyboard,
        ends,
    };
    commands::open(&menu, opening, window, cx);
}

/// What Left, Right and Escape do past a menu of the bar.
fn ends(bar: WeakEntity<Bar>) -> Ends {
    let escaped = bar.clone();
    Ends {
        step: Rc::new(move |forward, window, cx| {
            let Some(bar) = bar.upgrade() else {
                return;
            };
            let current = bar.read(cx).current;
            if let Some(next) = neighbor(&openable(&menus(cx)), current, forward) {
                open(&bar, next, true, window, cx);
            }
        }),
        escaped: Rc::new(move |window, cx| {
            let Some(bar) = escaped.upgrade() else {
                return;
            };
            if !bar.read(cx).returns {
                return;
            }
            // The menu has given the focus back to where it was.
            let focused = window.focused(cx);
            let focus = bar.update(cx, |bar, cx| {
                bar.keyboard = true;
                bar.from = focused.filter(|focused| *focused != bar.focus);
                cx.notify();
                bar.focus.clone()
            });
            focus.focus(window, cx);
        }),
    }
}

/// Gives an open menu what the application has now, or closes one that is gone.
fn refresh(bar: &Entity<Bar>, menus: &[OwnedMenu], window: &mut Window, cx: &mut App) {
    let (menu, skin, current) = {
        let bar = bar.read(cx);
        (bar.menu.clone(), bar.skin, bar.current)
    };
    let Some(owner) = menu.read(cx).open.as_ref().map(|open| open.owner.clone()) else {
        return;
    };
    let entries = lines(skin, menus, current, &owner, window, cx);
    if entries.is_empty() {
        commands::close(&menu, window, cx);
    } else {
        commands::refresh(&menu, &entries, cx);
    }
}

/// One name of the bar.
fn name(
    bar: &Entity<Bar>,
    index: usize,
    menu: &OwnedMenu,
    look: &BarLook,
    window: &Window,
    cx: &App,
) -> AnyElement {
    let state = bar.read(cx);
    let can = can_open(menu);
    let expanded = state.menu.read(cx).is_open() && state.current == index;
    let keyed = state.has_keyboard(window) && state.current == index;
    let (hover, open_fill) = (look.hover, look.open);
    let (pressed, hovered, clicked, measured) =
        (bar.clone(), bar.clone(), bar.clone(), bar.clone());
    div()
        .id(("name", index))
        .debug_selector(|| format!("{TITLE_SELECTOR}-{index}"))
        .role(Role::MenuItem)
        .aria_label(menu.name.clone())
        .aria_expanded(expanded)
        .when(keyed, StatefulInteractiveElement::aria_active_descendant)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .m(px(look.margin))
        .px(px(look.padding))
        .rounded(px(look.radius))
        .cursor_default()
        // So that a title bar under it takes no press for a drag of the window.
        .occlude()
        .text_color(if can { look.text } else { look.disabled })
        .when(expanded, |this| this.bg(open_fill))
        .when(can && !expanded, |this| {
            this.hover(move |style| style.bg(hover))
                .active(move |style| style.bg(open_fill))
        })
        .child(menu.name.clone())
        .children(
            keyed
                .then(|| focus_rings(look.radius, 0., look.focus))
                .into_iter()
                .flatten(),
        )
        .on_prepaint(move |bounds, _, cx| {
            measured.update(cx, |bar, _| {
                bar.names.insert(index, bounds);
            });
        })
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            window.prevent_default();
            cx.stop_propagation();
            if can {
                toggle(&pressed, index, window, cx);
            }
        })
        // While a menu is open, the pointer on another name opens that one.
        .on_hover(move |over, window, cx| {
            let state = hovered.read(cx);
            if *over && can && state.menu.read(cx).is_open() && state.current != index {
                open(&hovered, index, false, window, cx);
            }
        })
        // A press has done its part; this is a screen reader's.
        .on_click(move |event, window, cx| {
            if can && event.is_keyboard() {
                toggle(&clicked, index, window, cx);
            }
        })
        .into_any_element()
}

fn toggle(bar: &Entity<Bar>, index: usize, window: &mut Window, cx: &mut App) {
    let (menu, current) = {
        let bar = bar.read(cx);
        (bar.menu.clone(), bar.current)
    };
    if menu.read(cx).is_open() && current == index {
        commands::close(&menu, window, cx);
    } else {
        open(bar, index, false, window, cx);
    }
}

/// Notes a click made with Alt held, wherever in the window it is.
fn watch_clicks(bar: Entity<Bar>) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |_, (), window, _| {
            window.on_mouse_event(move |event: &MouseDownEvent, phase, _, cx| {
                if phase.capture() {
                    bar.update(cx, |bar, _| bar.alt_click = event.modifiers.alt);
                }
            });
        },
    )
    .absolute()
    .size_0()
}

impl AppMenuBar {
    fn bar(
        self,
        bar: &Entity<Bar>,
        menus: &[OwnedMenu],
        mut look: BarLook,
        panels: Vec<AnyElement>,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        look.text_size = text_size(bar.read(cx).skin, look.text_size, cx);
        let focus = bar.read(cx).focus.clone();
        let (keys, outside) = (bar.clone(), bar.clone());
        let mut element = div()
            .id(self.id)
            .role(Role::MenuBar)
            .when_some(self.accessibility_label, |this, label| {
                this.aria_label(label)
            })
            .track_focus(&focus)
            .flex()
            .flex_none()
            .h(px(look.height))
            .text_size(px(look.text_size))
            // A press between the names moves no focus.
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            // One elsewhere takes the keyboard off them.
            .on_mouse_down_out(move |_, window, cx| {
                if outside.read(cx).has_keyboard(window) {
                    outside.update(cx, |bar, cx| bar.leave(window, cx));
                }
            })
            .on_key_down(move |event, window, cx| key_on_names(&keys, event, window, cx));
        element.style().refine(&self.style);
        element
            .children(
                menus
                    .iter()
                    .enumerate()
                    .map(|(index, menu)| name(bar, index, menu, &look, window, cx)),
            )
            .child(watch_clicks(bar.clone()))
            .children(panels)
            .into_any_element()
    }

    fn button(
        self,
        bar: &Entity<Bar>,
        look: &ButtonLook,
        panels: Vec<AnyElement>,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let state = bar.read(cx);
        let (menu, focus, skin) = (state.menu.clone(), state.focus.clone(), state.skin);
        let is_open = menu.read(cx).is_open();
        // While its menu is open, the button is checked.
        let face = if is_open { look.open } else { look.closed };
        let label = self.accessibility_label.unwrap_or_else(|| MAIN_MENU.into());
        let button = BaseButton::new(self.id)
            .track_focus(&focus)
            .debug_selector(|| BUTTON_SELECTOR.to_owned())
            .accessibility_label(label.clone())
            .aria_expanded(is_open);
        let opened = bar.clone();
        let button = menu_button::listen(
            button,
            &menu,
            Rc::new(move |by_keyboard, window, cx| open(&opened, 0, by_keyboard, window, cx)),
        );
        let face = Face {
            look: face,
            skin,
            disabled: false,
            ring: !is_open && ring_shown(&focus, false, window),
            icon: Some(IconName::Menu),
            label: None,
            trailing: None,
            tooltip: (!is_open).then_some(label),
        };
        let measured = bar.clone();
        face.draw(button, &self.style)
            .occlude()
            .on_prepaint(move |bounds, _, cx| {
                measured.update(cx, |bar, _| {
                    bar.names.insert(0, bounds);
                });
            })
            .children(panels)
            .into_any_element()
    }
}

impl RenderOnce for AppMenuBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let drawn = drawn(skin, palette(cx));
        let menus = menus(cx);
        if matches!(drawn, Drawn::Nothing) || menus.is_empty() {
            return Empty.into_any_element();
        }
        let menu = window.use_keyed_state(
            ElementId::from((self.id.clone(), "menu")),
            cx,
            CommandMenu::new,
        );
        let kept = menu.clone();
        let bar = window.use_keyed_state(self.id.clone(), cx, |window, cx| {
            Bar::new(kept, skin, window, cx)
        });
        bar.update(cx, |bar, _| bar.skin = skin);
        refresh(&bar, &menus, window, cx);

        let mut look = commands_look(skin, palette(cx));
        look.menu.text_size = text_size(skin, look.menu.text_size, cx);
        let panels = rows::render(&menu, &look, window, cx);
        match drawn {
            Drawn::Nothing => Empty.into_any_element(),
            Drawn::Bar(look) => self.bar(&bar, &menus, look, panels, window, cx),
            Drawn::Button(look) => self.button(&bar, &look, panels, window, cx),
        }
    }
}
