# Check box: how each system draws it

macOS calls it a checkbox, Windows a check box, GNOME a check button.

Checked on 2026-12-05, against libadwaita 1.10.0, WinUI `winui3/release/2.7.0`, Apple's
macOS 27 UI kit and the Apple and Microsoft pages as they were that day. The values below
are the ones in `src/checkbox/look.rs`: change them together.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Toggles - Checkboxes", "Content Area", regular size, active window. Checked
  on 2026-12-05.
- [Apple HIG: Toggles](https://developer.apple.com/design/human-interface-guidelines/toggles),
  section on checkboxes: use. It gives no sizes or colors.

| Part | Value |
|---|---|
| Box | 16 px, radius 5.5, no border or shadow |
| Empty | black 10%, dark white 10% |
| Empty, pressed | black 19%, dark white 19% |
| Empty, disabled | black 5%, dark white 5% |
| Marked | accent; pressed with black 7%, dark white 8% |
| Marked, disabled | accent 45%, the mark half white |
| Mark | white: a check mark in the box's middle, a dash of 6.5 by 2 px |
| Pointer | no change |
| Label | 5 px after the box, 13 px medium, `#363636`, dark white |
| Label, disabled | `#b2b2b2`, dark white 25% |
| Keyboard focus | the ring of [button.md](button.md), around the box |

Not as in the system:

- The check mark is drawn here, not Apple's symbol; its line of 1.8 px is an estimate.
- The kit rounds corners continuously; GPUI rounds them as circles.
- The kit blends some colors; here they are laid over as usual.
- The disabled mark is one opaque color over the window's background, so the box does
  not show through it.

## Windows 11

Sources:

- [Microsoft Learn: Check boxes](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/checkbox):
  pictures and use.
- [`CheckBox_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/CheckBox_themeresources.xaml):
  sizes, states and which color each part takes.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

Geometry: box 20 px, radius 4 (`ControlCornerRadius`), border 1 px, mark 12 px, label
8 px after the box, 14 px text.

Empty (light / dark):

| State | Fill | Border |
|---|---|---|
| Rest | `#06000000` / `#19000000` | `#72000000` / `#8BFFFFFF` |
| Hover | `#0F000000` / `#0BFFFFFF` | as rest |
| Pressed | `#18000000` / `#12FFFFFF` | `#37000000` / `#28FFFFFF` |
| Disabled | none | `#37000000` / `#28FFFFFF` |

Marked, with a check mark or a dash, the box takes the colors of the accent button of
[button.md](button.md): its fill at rest, hover, pressed and disabled, and its text color
for the mark, which changes when pressed. The border has the fill's color.

The label is `#E4000000` / `#FFFFFF`, disabled `#5C000000` / `#5DFFFFFF`.

Focus: the ring of [button.md](button.md) around the whole control, label included, 7 px
past its sides and 9 px above and below (`FocusVisualMargin` -7,-3 around a control 32 px
high). Its corners follow `ControlCornerRadius`.

Not as in the source:

- The control is as high as its box, not 32 px with a minimum width of 120 px. The label
  is centered by the box, not set 5 px from the control's top.
- The marks are the library's own shapes, estimates of the glyphs of Segoe Fluent Icons:
  a check mark with a line of 1.5 px, a dash of 8 by 1.5 px. They do not animate.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Check boxes](https://developer.gnome.org/hig/patterns/controls/checkboxes.html):
  use.
- [`_checks.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_checks.scss):
  sizes, radius and the colors of the states.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the shares of the empty box and the disabled opacity.
- [`_drawing.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_drawing.scss):
  the focus ring.
- [`check.svg`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/assets/check.svg)
  and [`dash.svg`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/assets/dash.svg):
  the proportions of the marks.

| Part | Value |
|---|---|
| Box | 20 px (14 and 3 around), radius 6 |
| Mark | 14 px, the text color of the accent: a check mark with a line of 2 px, a bar of 12 by 4 px with round corners |
| Empty | 2 px inside the edge: text color at 15%, 20% under the pointer |
| Empty, pressed | filled with the text color at 25%, no border |
| Marked | accent; under 10% of the text color of the accent, pressed under `rgb(0 0 6 / 20%)` |
| Label | 4 px after the box |
| Keyboard focus | 2 px ring, accent 50%, inside the edge of `checkbutton`: 4 px past the control, 3 px without a label; radius 9 |
| Disabled | the control at 50% over the window |

The text color is `rgb(0 0 6 / 80%)` in light and white in dark.

Not as in the source:

- The marks are the library's own shapes with the proportions of libadwaita's
  `check.svg` and `dash.svg`, not copies of those files.
- The padding of `checkbutton` takes no room: the ring reaches past the control.
- The label's 11 pt is GNOME's default, followed by `set_adwaita_text_size`.
- libadwaita fades the disabled box as one picture. GPUI fades each part, so the mark
  takes the color that fade gives over the window's background. On another surface it is
  a little off.
- libadwaita adjusts the lightness of the accent for the focus ring. Here the ring takes
  the accent as it is.
- libadwaita animates the colors. Here they change at once.
- No selection mode (round check boxes in lists).

## Everywhere

- A click on the label checks too.
- A box with a dash becomes checked on a click.
- Space and Enter check, as GPUI clicks the focused element. Whether each system's own
  check box takes Enter was not checked.
- No look for high contrast.
- The tooltip: [tooltip.md](tooltip.md).
