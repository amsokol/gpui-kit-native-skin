//! A button that opens a menu: [`gpui::base::Button`] behaves, `menu` is the menu, and
//! this module draws the button and opens the menu from it.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::{Button as BaseButton, ElementExt as _};
use gpui::component::{Icon, IconName, Sizable as _};
use gpui::prelude::*;
use gpui::{
    App, ElementId, Entity, FocusHandle, KeyDownEvent, MouseButton, SharedString, StyleRefinement,
    Window, px,
};

use self::look::{MenuButtonLook, menu_button_look};
use crate::Skin;
use crate::button::{Face, ring_shown};
use crate::draw::palette;
use crate::menu::commands::{self, CommandMenu, Entry, OnFlag, Opening};
use crate::menu::items::PopupMenu;
use crate::menu::look::commands_look;
use crate::menu::place::At;
use crate::menu::rows;
use crate::skin::text_size;

/// How tests find the button.
const BUTTON_SELECTOR: &str = "native-skin-menu-button";

/// A button that opens a menu of commands below itself, as the system's does: a
/// pull-down button of the Mac, a drop-down button of Windows, a menu button of GNOME.
///
/// A press opens and closes it. From the keyboard Enter, Space and Down open it with its
/// first command highlighted.
///
/// The actions of the commands are sent from what had the focus as the menu opened, or
/// from the button when nothing had it: handle them where both paths reach, such as the
/// window's root.
///
/// [`Styled`] methods apply on top of the skin's look.
///
/// ```
/// use gpui::component::IconName;
/// use gpui_kit_native_skin::{MenuButton, PopupMenu, PopupMenuItem};
///
/// # fn toolbar() -> MenuButton {
/// MenuButton::new("file").label("File").menu(
///     PopupMenu::new()
///         .item(PopupMenuItem::new("New Window").on_click(|_, _| {}))
///         .item(PopupMenuItem::new("Close").icon(IconName::Close).on_click(|_, _| {})),
/// )
/// # }
/// ```
#[derive(IntoElement)]
pub struct MenuButton {
    id: ElementId,
    label: Option<SharedString>,
    icon: Option<IconName>,
    menu: PopupMenu,
    disabled: bool,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    style: StyleRefinement,
}

impl MenuButton {
    /// A button with this id, empty until it gets a label or an icon, and a menu.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            icon: None,
            menu: PopupMenu::new(),
            disabled: false,
            skin: None,
            tooltip: None,
            accessibility_label: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the text of the button.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the icon, shown before the label or alone.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets the menu the button opens.
    #[must_use]
    pub fn menu(mut self, menu: PopupMenu) -> Self {
        self.menu = menu;
        self
    }

    /// Whether the button ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this button and its menu a skin of their own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the text shown while the pointer rests on the button.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the name a screen reader announces, when the label is not it. A button
    /// with an icon alone needs one.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for MenuButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What opening the menu from the button takes.
struct Trigger {
    menu: Entity<CommandMenu>,
    entries: Rc<[Entry]>,
    focus: FocusHandle,
    skin: Skin,
}

impl Trigger {
    fn open(&self, by_keyboard: bool, window: &mut Window, cx: &mut App) {
        // The commands go where the focus was, which a press on this button does not
        // move; with the focus nowhere, to the button.
        let owner = window.focused(cx).unwrap_or_else(|| self.focus.clone());
        let opening = Opening {
            entries: self.entries.clone(),
            at: At::Control(self.menu.read(cx).control),
            owner,
            skin: self.skin,
            by_keyboard,
            ends: None,
        };
        commands::open(&self.menu, opening, window, cx);
    }
}

/// Lets the presses and keys of `button` open and close `menu`, which `open` opens.
pub(crate) fn listen(button: BaseButton, menu: &Entity<CommandMenu>, open: OnFlag) -> BaseButton {
    let toggle = {
        let (menu, open) = (menu.clone(), open.clone());
        Rc::new(move |by_keyboard, window: &mut Window, cx: &mut App| {
            if menu.read(cx).is_open() {
                commands::close(&menu, window, cx);
            } else {
                open(by_keyboard, window, cx);
            }
        })
    };
    let (clicked, menu) = (toggle.clone(), menu.clone());
    button
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            // The focus stays where it is, and a title bar under the button does not
            // start to move the window.
            window.prevent_default();
            cx.stop_propagation();
            toggle(false, window, cx);
        })
        // A press has done its part; this is Enter and Space.
        .on_click(move |event, window, cx| {
            if event.is_keyboard() {
                clicked(true, window, cx);
            }
        })
        .on_key_down(move |event: &KeyDownEvent, window, cx| {
            let stroke = &event.keystroke;
            if stroke.key == "down" && !stroke.modifiers.modified() && !menu.read(cx).is_open() {
                cx.stop_propagation();
                open(true, window, cx);
            }
        })
}

impl RenderOnce for MenuButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let disabled = self.disabled;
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
        // A button disabled while its menu is up closes it, before the frame goes without
        // the menu: the blur of that would close it with the focus left on it.
        if disabled && menu.read(cx).is_open() {
            commands::close(&menu, window, cx);
        }
        let open = menu.read(cx).is_open();

        let MenuButtonLook {
            mut face,
            arrow_size,
            arrow_gap,
            arrow_color,
            arrow_by_an_icon,
        } = menu_button_look(skin, palette(cx));
        face.metrics.text_size = text_size(skin, face.metrics.text_size, cx);
        // While its menu is open, the button stays pressed.
        if open {
            face.rest = face.pressed;
            face.hover = face.pressed;
        }
        let icon_alone = self.icon.is_some() && self.label.is_none();
        let arrow = (!icon_alone || arrow_by_an_icon).then(|| {
            gpui::div()
                .flex()
                .flex_none()
                // The button's own gap is between all it holds.
                .ml(px(arrow_gap - face.metrics.gap))
                .when_some(arrow_color.filter(|_| !disabled), Styled::text_color)
                .child(Icon::new(IconName::ChevronDown).with_size(px(arrow_size)))
                .into_any_element()
        });

        let trigger = Trigger {
            menu: menu.clone(),
            entries,
            focus: focus.clone(),
            skin,
        };
        let mut button = BaseButton::new(self.id)
            .track_focus(&focus)
            .disabled(disabled)
            .debug_selector(|| BUTTON_SELECTOR.to_owned())
            .aria_expanded(open);
        if let Some(name) = self.accessibility_label.or_else(|| self.label.clone()) {
            button = button.accessibility_label(name);
        }
        if !disabled {
            button = listen(
                button,
                &menu,
                Rc::new(move |by_keyboard, window, cx| trigger.open(by_keyboard, window, cx)),
            );
        }
        let control = menu.clone();
        let mut look = commands_look(skin, palette(cx));
        look.menu.text_size = text_size(skin, look.menu.text_size, cx);
        let drawn = if open {
            rows::render(&menu, &look, window, cx)
        } else {
            Vec::new()
        };

        let face = Face {
            look: face,
            skin,
            disabled,
            ring: !open && ring_shown(&focus, disabled, window),
            icon: self.icon,
            label: self.label,
            trailing: arrow,
            tooltip: self.tooltip.filter(|_| !open),
        };
        face.draw(button, &self.style)
            .on_prepaint(move |bounds, _, cx| {
                control.update(cx, |menu, _| menu.control = bounds);
            })
            .children(drawn)
    }
}
