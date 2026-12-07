# Toggle: how each system draws it

Checked on 2026-12-07, against Apple's macOS 27 UI kit, libadwaita 1.10.0 and WinUI
`winui3/release/2.7.0`. The values below are the ones in `src/look.rs`: change them
together.

This file holds links, not pictures: screenshots of the systems have no license that
lets this repository distribute them.

A toggle has a push button's size, shape, text, focus ring and tooltip in every system
([button.md](button.md)). This file says what differs. "Accent" is the theme's `primary`
color.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Buttons", "Content Area", "Toggle", regular size, active window.
- [Apple HIG: Toggles](https://developer.apple.com/design/human-interface-guidelines/toggles):
  use. It gives no sizes or colors.

Geometry, as a push button: 24 px, radius 6, side padding 16, 13 px medium.

| State | Off, light | Off, dark | On |
|---|---|---|---|
| Rest, hover | black 5%, text black 85% | white 5%, text white | accent 6%, text accent |
| Pressed | black 13% | white 13% | accent 16% |
| Disabled | black 2%, text black 25% | white 2%, text white 25% | accent 2%, text accent 40% |

Not as in the system:

- The kit's toggle shows a second icon while on. Here the icon and label stay.
- The kit has no hover, as for a push button.
- The kit also has toggles "Over-glass", for controls that lie on Liquid Glass, such as
  those of a toolbar. This is the toggle of the content area, which has no glass.
- What [button.md](button.md) says of corners, icons and the font holds here too.

## Windows 11

Sources:

- [Microsoft Learn: ToggleButton](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.primitives.togglebutton):
  what it is and its states.
- [`ToggleButton_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/ToggleButton_themeresources.xaml):
  which color each state takes.

Off, it takes the colors of the standard button; on (`Checked`), those of the accent
button, so the values are the two tables of [button.md](button.md), and its notes hold
here too.

Not as in the source:

- WinUI's `ToggleButton` can also be indeterminate. This one is on or off.

## GNOME (Adwaita)

Sources:

- [GTK: GtkToggleButton](https://docs.gtk.org/gtk4/class.ToggleButton.html): pictures
  and use.
- [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_buttons.scss):
  the colors of `:checked`.

Off, it is the standard button. On, it is filled with the window's text color:

| State | Fill |
|---|---|
| Rest | at 30% |
| Hover | at 35% |
| Pressed | at 40% |
| Disabled | at 30%, the whole button at 50% opacity |

Not as in the source:

- libadwaita animates the background for 200 ms. Here it changes at once.
