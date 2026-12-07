# Menu button: how each system draws it

`MenuButton` is a push button that opens a menu of commands below itself. macOS calls it
a pull-down button, Windows a drop-down button, GNOME a menu button. The menu is
described in [menu.md](menu.md), the button in [button.md](button.md); here is only what
the two together add.

Checked on 2026-12-07. The values are the ones in `src/menu_button/look.rs`: change them
together.

## Sources

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Pop-up and Pull-down Buttons", "Pulldown Buttons", "Content Area".
- [`DropDownButton.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/DropDownButton/DropDownButton.xaml)
  and its `themeresources`.
- [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_buttons.scss),
  `menubutton`.

## The button

| Part | macOS | Windows 11 | GNOME |
|---|---|---|---|
| Padding | 12 | 11, as a button | 9 |
| Arrow | down, 12 px | down, 12 px, `#9E000000` / `#C5FFFFFF` | down, 16 px |
| To the arrow | 6 px | 8 px | 4 px |
| With an icon alone | has the arrow | has the arrow | has none |
| Menu below | 4 px (estimate), its left edge with the button's | 4 px (`FlyoutMargin`), the same | centered, past an arrow of 12 px |

The button stays pressed while its menu is open.

## Everywhere

- A press opens and closes the menu. Enter, Space and Down open it with its first
  command highlighted.
- The focus stays where it was while the menu is closed by a press, so a command such as
  Copy goes to the field that had it. With the focus nowhere, the actions go from the
  button.
- The arrows are GPUI Kit's chevron, not the system's glyph. The button has no split
  variant with an action of its own.
