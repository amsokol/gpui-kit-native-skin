//! A menu of commands over what the application wraps in it. The menu is `menu`'s; this
//! module opens it as each system does.

#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::{ElementExt as _, GlobalState};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, ElementId, Entity, FocusHandle, KeyDownEvent, Keystroke, MouseButton, Pixels,
    Point, StyleRefinement, Window, div, point,
};

use crate::Skin;
use crate::draw::palette;
use crate::menu::commands::{self, CommandMenu, Entry, Opening};
use crate::menu::items::PopupMenu;
use crate::menu::look::commands_look;
use crate::menu::place::At;
use crate::menu::rows;
use crate::skin::text_size;

/// How tests find the area.
const AREA_SELECTOR: &str = "native-skin-context-menu";

/// Gives what it wraps a menu of commands.
///
/// A right click opens it at the pointer, on the Mac a click with Control too. In
/// Windows and GNOME, Shift+F10 and the Menu key open it while the focus is inside. A
/// text field inside keeps its own menu.
///
/// The area takes the focus as it is pressed, so that the actions of the commands reach
/// it and what is around it.
///
/// ```
/// use gpui::{ParentElement as _, div};
/// use gpui_kit_native_skin::{ContextMenu, PopupMenu, PopupMenuItem};
///
/// # fn canvas() -> ContextMenu {
/// ContextMenu::new("canvas")
///     .menu(PopupMenu::new().item(PopupMenuItem::new("Paste").on_click(|_, _| {})))
///     .child(div().child("Right-click here"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    menu: PopupMenu,
    skin: Option<Skin>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ContextMenu {
    /// An area with this id, empty until it gets children and a menu.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            menu: PopupMenu::new(),
            skin: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    /// Sets the menu of the area.
    #[must_use]
    pub fn menu(mut self, menu: PopupMenu) -> Self {
        self.menu = menu;
        self
    }

    /// Gives the menu a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }
}

impl Styled for ContextMenu {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ContextMenu {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

/// What opening the menu of the area takes.
#[derive(Clone)]
struct Area {
    menu: Entity<CommandMenu>,
    entries: Rc<[Entry]>,
    focus: FocusHandle,
    skin: Skin,
}

impl Area {
    fn open(&self, position: Point<Pixels>, by_keyboard: bool, window: &mut Window, cx: &mut App) {
        // An open menu has the focus: closing it gives that back first.
        if self.menu.read(cx).is_open() {
            commands::close(&self.menu, window, cx);
        }
        // The commands go to what has the focus inside, or to the area itself.
        let owner = if self.focus.contains_focused(window, cx) {
            window.focused(cx)
        } else {
            None
        };
        let owner = owner.unwrap_or_else(|| {
            self.focus.focus(window, cx);
            self.focus.clone()
        });
        let opening = Opening {
            entries: self.entries.clone(),
            at: At::Pointer(position),
            owner,
            skin: self.skin,
            by_keyboard,
            ends: None,
        };
        commands::open(&self.menu, opening, window, cx);
    }

    /// Where a menu opened by the keyboard goes: the area's top left corner, and the
    /// middle of its top in GNOME, which centers its menus.
    fn corner(&self, cx: &App) -> Point<Pixels> {
        let bounds = self.menu.read(cx).control;
        match self.skin {
            #[cfg(feature = "adwaita")]
            Skin::Adwaita => point(bounds.center().x, bounds.top()),
            #[cfg(any(feature = "macos", feature = "windows"))]
            _ => bounds.origin,
        }
    }
}

/// Whether Control with a click opens a menu: on the Mac.
fn control_click_opens(skin: Skin) -> bool {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => true,
        #[cfg(any(feature = "windows", feature = "adwaita"))]
        _ => false,
    }
}

/// Whether `stroke` is a key that opens the menu: none on the Mac.
fn opens(skin: Skin, stroke: &Keystroke) -> bool {
    let held = stroke.modifiers;
    if control_click_opens(skin) || held.control || held.alt || held.platform {
        return false;
    }
    match stroke.key.as_str() {
        "f10" => held.shift,
        "menu" => !held.shift,
        _ => false,
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let menu = window.use_keyed_state(
            ElementId::from((self.id.clone(), "menu")),
            cx,
            CommandMenu::new,
        );
        let focus = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let entries = self.menu.into_entries();
        commands::refresh(&menu, &entries, cx);

        let mut look = commands_look(skin, palette(cx));
        look.menu.text_size = text_size(skin, look.menu.text_size, cx);
        let drawn = rows::render(&menu, &look, window, cx);

        let area = Area {
            menu: menu.clone(),
            entries,
            focus: focus.clone(),
            skin,
        };
        let (released, keyed) = (area.clone(), area.clone());
        let mut element = div()
            .id(self.id)
            .debug_selector(|| AREA_SELECTOR.to_owned())
            .track_focus(&focus)
            // On release, as a field opens its own.
            .on_mouse_up(MouseButton::Right, move |event, window, cx| {
                cx.stop_propagation();
                let popup = GlobalState::is_in_deferred_context(cx);
                let (area, position) = (released.clone(), event.position);
                // After what is inside, which opens its menu after this too.
                window.defer(cx, move |window, cx| {
                    if popup || !GlobalState::is_in_deferred_context(cx) {
                        area.open(position, false, window, cx);
                    }
                });
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                if opens(keyed.skin, &event.keystroke) {
                    cx.stop_propagation();
                    let position = keyed.corner(cx);
                    keyed.open(position, true, window, cx);
                }
            });
        if control_click_opens(skin) {
            element = element.capture_any_mouse_down(move |event, window, cx| {
                if event.button == MouseButton::Left && event.modifiers.control {
                    // Such a click is a right click: nothing under it hears of it.
                    cx.stop_propagation();
                    window.prevent_default();
                    area.open(event.position, false, window, cx);
                }
            });
        }
        element.style().refine(&self.style);
        let measured = menu;
        element
            .children(self.children)
            .on_prepaint(move |bounds, _, cx| {
                measured.update(cx, |menu, _| menu.control = bounds);
            })
            .children(drawn)
    }
}
