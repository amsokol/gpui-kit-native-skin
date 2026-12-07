# Menus: how each system draws them

The menu of commands of `MenuButton` ([menu-button.md](menu-button.md)), of
`ContextMenu`, and of `Input` and `Textarea`. All three are one menu.

The text field's menu was checked on 2026-12-05, the rest on 2026-12-07, against
libadwaita 1.10.0, GTK 4.20.0, WinUI `winui3/release/2.7.0` and Apple's macOS 27 UI kit.
The values below are the ones in `src/menu/`: change them together. The panel
(background, border, radius, shadows) and the colors of a row under the pointer are
those of the list of a select, in [select.md](select.md).

## The commands of a text field

| Skin | Commands |
|---|---|
| macOS | Cut, Copy, Paste, a line, Select All |
| Windows 11 | Cut `Ctrl+X`, Copy `Ctrl+C`, Paste `Ctrl+V`, Undo `Ctrl+Z`, Select All `Ctrl+A` |
| GNOME | Cut, Copy, Paste, Delete, a line, Select All |

Cut and Copy need a selection, and a password gives neither. Delete needs a selection.
Cut, Paste, Delete and Undo need a field that can be changed. Paste needs text on the
clipboard, read as the menu opens. Select All needs text in the field, a placeholder not
counting, as in GTK; for Windows and macOS this was not checked. Undo is offered whether
or not there is anything to undo: GPUI Kit doesn't tell. The text is English until
`set_input_menu_labels`.

## What a menu can have

A command, with an icon, keys, a check or as one of a group; a title of a group; a line
between groups; and a submenu. A menu has a column for checks, and one for icons, only
if some line of it has one; then every label starts after them.

The keys of a command are those bound to its action where the command will be done, the
first of them. Each system writes them its way:

| Skin | Example |
|---|---|
| macOS | `⌃⌥⇧⌘K`, signs for keys such as `↩` and `⌫` |
| Windows 11 | `Win+Ctrl+Alt+Shift+K`, `Esc`; this order is a convention, not checked |
| GNOME | `Shift+Ctrl+Alt+Super+K`, the order of GTK's `gtk_accelerator_get_label` |

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Menus", regular size.
- [Apple HIG: Menus](https://developer.apple.com/design/human-interface-guidelines/menus)
  and [Context menus](https://developer.apple.com/design/human-interface-guidelines/context-menus):
  use. They give no sizes or colors.

| Part | Light | Dark |
|---|---|---|
| Row | 24 px, radius 8, 11 px to its text, 13 px medium | the same |
| Check | a column of 14 px, 5 px in, 4 px to the label (23 px) | the same |
| Icon | 16 px, 8 px to the label (estimate; the kit's symbols are 11 px wide) | the same |
| Title of a group | 13 px bold, `#737373` | `#8a8a8a` |
| Arrow of a submenu | 12 px, `#4c4c4c`, 8 px after the label | white 75% (estimate) |
| Row of an open submenu | black 7% | white 8% |
| Disabled command | black 30% | white 30% |
| Keys | as a disabled command, 24 px after the label | the same |
| Line between groups | 1 px in 11 px of height, 11 px from the row's ends, black 7% | white 8% |

The kit's plus-darker black and plus-lighter grays are taken as black and white of that
share. Its Liquid Glass is imitated as for the list of a select.

A submenu opens beside its row at once. The pointer over another row closes it after
300 ms, an estimate that stands for the tolerance macOS has for a pointer heading to the
submenu. Both are estimates, as is that Escape closes the whole menu.

Not as in the system:

- The commands the system adds, such as Look Up and Translate, are not in a text field's
  menu, and its keys are not written, as the system's text menu doesn't.
- A check is GPUI Kit's, not Apple's symbol, and so are the arrows.
- A menu opens only under a click, not by holding the button and dragging to a command.

## Windows 11

Sources:

- [Microsoft Learn: Menus and context menus](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/menus-and-context-menus):
  pictures and use.
- [`MenuFlyout_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml):
  sizes, with the narrow padding it takes for a mouse, and which color each part takes.
- [`RadioMenuFlyoutItem_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/RadioMenuFlyoutItem/RadioMenuFlyoutItem_themeresources.xaml):
  one of a group.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

| Part | Light | Dark |
|---|---|---|
| Panel's padding | 2 above and below, a row's margin 4,2 | the same |
| Row | 28 px, radius 4, padding 11, 14 px | the same |
| Check | 12 px, then 16 px; a column of 28 | the same |
| One of a group | a dot of 6 px in the same column (the size is an estimate of the glyph) | the same |
| Icon | 16 px, then 12 px; a column of 28 | the same |
| Check, dot, arrow of a resting row | `#9E000000` | `#C5FFFFFF` |
| Arrow of a submenu | 12 px, 24 px after the label | the same |
| Disabled command | `#5C000000` | `#5DFFFFFF` |
| Line between groups | 1 px from edge to edge, `#0F000000` | `#15FFFFFF` |
| Keys | 12 px, 24 px after the label, `#9E000000` | `#C5FFFFFF` |
| Title of a group | 12 px, `#9E000000`, 28 px high (estimate; WinUI has none) | `#C5FFFFFF` |

A submenu opens after the pointer rests 400 ms on its row (`DefaultMenuShowDelay`), and
closes after as long on another. It covers the menu by 4 px, on the left where there is
no room on the right. Escape closes it alone.

Not as in the system:

- A text box of Windows 11 shows a `TextCommandBarFlyout`, with icons. This is a plain
  `MenuFlyout`.
- The flyout is acrylic in WinUI. Here it is a solid color in its place.
- The check and arrows are GPUI Kit's, not glyphs of Segoe Fluent Icons.
- The delay of the system's own setting is not read.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Menus](https://developer.gnome.org/hig/patterns/controls/menus.html): use.
- [`_menus.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_menus.scss):
  rows, checks, titles, keys, arrows and the margins of a line.
- [`_popovers.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_popovers.scss):
  the panel.
- [`_misc.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_misc.scss)
  and [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the line's color, and how faint a disabled row is.
- [`gtkpopovermenu.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtkpopovermenu.c),
  [`gtkmodelbutton.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtkmodelbutton.c) and
  [`gtkpopover.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtkpopover.c): submenus,
  keys and the arrow.
- [`gtktext.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtktext.c),
  `gtk_text_get_menu_model`: the commands of a field and their order.

| Part | Value |
|---|---|
| Row | 32 px, radius 9, padding 12 |
| Check | 18 px (14 px and 2 px of padding), 2 px into the padding, 6 px to the label |
| One of a group | a ring of 18 px, 1 px in the text color at 30%, with a dot of 6 px |
| Icon | 16 px, 6 px to the label (estimate: GTK shows no icon beside a label) |
| Title of a group | bold, 32 px from the edge, 26 px high |
| Arrow of a submenu | 16 px, the text color at 30% |
| Disabled command | the text at 50% |
| Keys | the text at 55%, 12 px after the label |
| Line between groups | 1 px, 6 px above and below, the text at 15% |
| Arrow of the menu | 24 px wide, 12 px high, toward what it opened from |

The menu is centered under what opened it, or above it where there is no room. A submenu
takes the menu's place in the same panel, with a row at the top that goes back; Right or
a click opens it, Left on that row or a click goes back, and the pointer alone opens
nothing.

Not as in the system:

- No slide as a submenu comes and goes.
- The arrow has no shadow: GPUI casts one from rectangles alone.
- Icons are shown beside labels, which GTK doesn't.
- No "Change direction" and no "Insert Emoji" in a text field's menu.
- The checks and arrows are GPUI Kit's.

## Everywhere

- A menu stays inside the window, 8 px from its edges: unlike the system's, it can't go
  past them. One taller than the window is cut off; it does not scroll.
- It takes the focus. The arrows, Home and End move over what can be chosen, Enter and
  Space choose, Right opens a submenu, Left leaves it, and Escape, Tab and a press
  elsewhere close the menu. Letters do not jump to a command, and there are no
  underlined letters of Windows.
- Once a command is chosen, the menu closes, the focus goes back to what had it, and
  the command is done there: `on_click` first, then the action.
- A screen reader is not told that a command can't be done: GPUI has no way to say it.
- No suggestions of a spell checker.

## `ContextMenu`

- A right click opens it on the button's release, as a text field's menu does, also on
  the Mac and in GNOME, which open it on the press. On the Mac a click with Control
  opens it too, and nothing under it hears of that click; a field inside opens this menu
  so, not its own.
- In Windows and GNOME, Shift+F10 and the Menu key open it while the focus is inside: at
  the area's top left corner, and in GNOME centered at its top (an estimate).
- The area takes the focus as it is pressed, so that actions reach it.
- A text field inside keeps its own menu for a right click.

## A text field's menu

- The menu opens at the pointer. Only the pointer opens it: Shift+F10 and the Menu key,
  which open it in Windows and GNOME, do nothing here, since GPUI Kit's field has no
  command for them. In a `ContextMenu` they open the area's menu.
- A field inside a popup has no menu: GPUI Kit's field doesn't ask for one there.
- A right click on the padding at either end of an `Input` opens nothing: GPUI Kit's
  field asks for the menu from its text alone. A `Textarea` opens it there too.
