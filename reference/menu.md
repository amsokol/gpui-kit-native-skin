# Menus: how each system draws them

The menu of commands that a right click opens. So far only `Input` and `Textarea` have
one; the library has no menu for the application's own elements.

All checked on 2026-12-05, against libadwaita 1.10.0, GTK 4.20.0 and WinUI
`winui3/release/2.7.0`. The values below are the ones in `src/menu/look.rs`: change them
together. The panel (background, border, radius, shadows) and the colors of a row under
the pointer are those of the list of a select, in [select.md](select.md).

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

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Menus", "Menu without Selection", regular size.
- [Apple HIG: Context menus](https://developer.apple.com/design/human-interface-guidelines/context-menus):
  use. It gives no sizes or colors.

| Part | Light | Dark |
|---|---|---|
| Row | 24 px, radius 8, 11 px to its text, 13 px medium | the same |
| Disabled command | black 30% | white 30% |
| Line between groups | 1 px in 11 px of height, 11 px from the row's ends, black 7% | white 8% |

The kit's plus-darker black and plus-lighter grays are taken as black and white of that
share. Its Liquid Glass is imitated as for the list of a select.

Not as in the system:

- The commands the system adds, such as Look Up and Translate, are not there.
- The keys of a command are not written, as the system's text menu doesn't.

## Windows 11

Sources:

- [Microsoft Learn: Menus and context menus](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/menus-and-context-menus):
  pictures and use.
- [`MenuFlyout_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/MenuFlyout_themeresources.xaml):
  sizes, with the narrow padding it takes for a mouse, and which color each part takes.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

| Part | Light | Dark |
|---|---|---|
| Panel's padding | 2 above and below, a row's margin 4,2 | the same |
| Row | 28 px, radius 4, padding 11, 14 px | the same |
| Disabled command | `#5C000000` | `#5DFFFFFF` |
| Line between groups | 1 px from edge to edge, `#0F000000` | `#15FFFFFF` |
| Keys | 12 px, 24 px after the label, `#9E000000` | `#C5FFFFFF` |

Not as in the system:

- A text box of Windows 11 shows a `TextCommandBarFlyout`, with icons. This is a plain
  `MenuFlyout`.
- The flyout is acrylic in WinUI. Here it is a solid color in its place.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Menus](https://developer.gnome.org/hig/patterns/controls/menus.html): use.
- [`_menus.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_menus.scss):
  rows, keys and the margins of a line.
- [`_misc.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_misc.scss)
  and [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the line's color, and how faint a disabled row is.
- [`gtktext.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtktext.c),
  `gtk_text_get_menu_model`: the commands of a field and their order.

| Part | Value |
|---|---|
| Row | 32 px, radius 9, padding 12 |
| Disabled command | the text at 50% |
| Line between groups | 1 px, 6 px above and below, the text at 15% |

Not as in the system:

- No "Change direction" and no "Insert Emoji".
- The menu has no arrow and opens at the pointer.

## Everywhere

- The menu opens with its top left corner at the pointer, and stays inside the window:
  unlike the system's menu, it can't go past the window's edges.
- Only the pointer opens it. Shift+F10 and the Menu key, which open it in Windows and
  GNOME, do nothing: GPUI Kit's field has no command for them.
- It takes the focus. The arrows, Home and End move over the commands that can be done,
  Enter and Space do one, Escape, Tab and a press elsewhere close it. The focus goes back
  to the field, and the command is done there.
- No submenus and no icons, and no suggestions of a spell checker.
- A field inside a popup has no menu: GPUI Kit's field doesn't ask for one there.
- A right click on the padding at either end of an `Input` opens nothing: GPUI Kit's
  field asks for the menu from its text alone. A `Textarea` opens it there too.
- A screen reader is not told that a command can't be done: GPUI has no way to say it.
