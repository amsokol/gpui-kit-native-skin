# Radio button: how each system draws it

macOS and Windows call it a radio button; in GNOME it is a check button in a group.

Checked on 2026-12-05, against libadwaita 1.10.0, GTK 4.20.0, WinUI
`winui3/release/2.7.0`, Apple's macOS 27 UI kit and the Apple and Microsoft pages as
they were that day. The values below are the ones in `src/radio/look.rs`: change them
together.

A radio button is drawn as the check box of its system with a round box and a dot for its
mark. What is not listed here, the colors of the circle, the label and the ring, is in
[checkbox.md](checkbox.md).

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Toggles - Radio Buttons", "Content Area", regular size, active window. Checked
  on 2026-12-05.
- [Apple HIG: Toggles](https://developer.apple.com/design/human-interface-guidelines/toggles),
  section on radio buttons: use. It gives no sizes or colors.

| Part | Value |
|---|---|
| Circle | 16 px; its colors are those of [checkbox.md](checkbox.md) |
| Dot | 4.8 px, white |
| Label | 3 px after the circle |
| Between buttons | 6 px in a column, 12 px in a row (an estimate: the kit has no group) |
| Keyboard focus | around the circle |

## Windows 11

Sources:

- [Microsoft Learn: Radio buttons](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/radio-button):
  pictures and use.
- [`RadioButton_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/RadioButton_themeresources.xaml):
  sizes, states and which color each part takes.

| Part | Value |
|---|---|
| Circle | 20 px, border 1 px; the colors of the check box |
| Dot | 12 px; 14 under the pointer, 10 pressed, 14 disabled |
| Dot's color | the text color of the accent, in every state |
| Empty, pressed | a dot of 4 px of that color |
| Label | 8 px after the circle |
| Between buttons | 12 px in a column: the buttons are 32 px high around circles of 20 |
| Keyboard focus | around the whole control, `FocusVisualMargin` -7,-3 |

Not as in the source:

- 20 px between the buttons of a row is an estimate.
- The control is as high as its circle, not 32 px with a minimum width of 120 px.
- The dot has no border (`CircleElevationBorderBrush`), and its size does not animate.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Radio buttons](https://developer.gnome.org/hig/patterns/controls/radio-buttons.html):
  use.
- [`_checks.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_checks.scss):
  sizes and the colors of the states, shared with check buttons.
- [`bullet.svg`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/assets/bullet.svg):
  the dot.
- [`gtkcheckbutton.c`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.20.0/gtk/gtkcheckbutton.c):
  a button in a group has the style class `grouped`.

| Part | Value |
|---|---|
| Circle | 20 px |
| Dot | 8 px, the text color of the accent |
| Between buttons | 8 px: the padding of 4 px of two buttons next to each other |
| Keyboard focus | the check button's ring with round ends (`.grouped`) |

Not as in the source:

- The spacing a box adds between its buttons differs between applications; none is added.
- The rest is as for the check box.

## Everywhere

- A group is one stop for Tab, on the checked button or the first enabled one. The arrow
  keys move and check, skipping disabled buttons and going round: the behavior of
  `gpui::base::RadioGroup`, which follows the ARIA radio group pattern. Whether each
  system does the same was not checked.
- `gpui::base::RadioGroup` of GPUI Kit 0.13.0 picks its tab stop during a frame and asks
  for the next one in a way that does nothing then. The library asks for it again, after
  the frame; without that Tab skips a group just shown.
- Space checks the focused button. Enter does too, as GPUI clicks the focused element.
- A checked button cannot be unchecked by a click.
- A group has no name of its own for a screen reader.
- No look for high contrast.
- The tooltip: [tooltip.md](tooltip.md).
