# Application menu: how each system shows it

`AppMenuBar` shows the menus given to `cx.set_menus` in a window. macOS has them at the
top of the screen, where GPUI puts them, Windows in a menu bar, GNOME under a button in
the header bar. The menus that open are described in [menu.md](menu.md).

Checked on 2026-12-07. The values are the ones in `src/app_menu_bar/look.rs`: change them
together.

## Sources

- [`MenuBar_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/MenuBar/MenuBar_themeresources.xaml),
  `MenuBarItem.xaml` and `MenuBarItem.cpp` beside it.
- [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_buttons.scss),
  `button.flat`, with the colors of
  [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss).

## Windows 11: the bar

| Part | Light | Dark |
|---|---|---|
| Bar | 40 px high | the same |
| Name | 10 px to each side, 4 px around it, radius 4, 14 px | the same |
| Text | `#E4000000` | `#FFFFFF` |
| Under the pointer | `#09000000` | `#0FFFFFFF` |
| Pressed, or its menu open | `#06000000` | `#0AFFFFFF` |
| A menu that can't open | text `#5C000000` | `#5DFFFFFF` |
| Menu | 4 px below (estimate), its left edge with the name's | the same |

The keyboard's ring is a button's.

- A press opens and closes a menu. While one is open, the pointer on another name opens
  that one.
- Left and Right in a menu go to the neighbor's, round the ends. Right on a submenu goes
  into it, Left in a submenu closes it.
- Alt alone or F10 puts the keyboard on the first name. There Left and Right move, Enter,
  Space and Down open the menu with its first command highlighted, and Escape, Alt or F10
  give the focus back, as a press elsewhere does. Escape in a menu opened this way
  returns to its name.
- The names have no letters of their own, as in Alt+F: GPUI's menus carry none.

## GNOME: the button

A flat button of 34 px with a radius of 9 and an icon of 16 px: `currentColor` 7% under
the pointer, 16% pressed. While its menu is open GTK keeps it checked: 10%, 13% under
the pointer, 19% pressed. Its name and tooltip are "Main Menu" (not checked
against a source). The icon is GPUI Kit's, not `open-menu-symbolic`.

Under it each of the application's menus is a submenu; the commands of an application
with one menu stand there at once. F10 opens and closes it.

## macOS

Nothing is drawn in the window, in this skin on any system. The Mac draws the menu GPUI
gives it, in its own look.

## Everywhere

- A command is sent from what had the focus as the menu opened. One that nothing there
  and nothing in the whole application handles is disabled, as on the Mac.
- Alt and F10 are the menu's only if no binding and no element takes them. A click with
  Alt held is not Alt alone.
- A command that is checked has a check; the column of checks is there only in a menu
  with one. A menu the system fills, such as Services, is left out, and a menu with
  nothing else can't be opened.
- The names don't shrink or fold away in a narrow window.
- A dialog of this library stops Alt and F10; one of GPUI Kit does not.
- Another window taking over takes the keyboard off the names.
