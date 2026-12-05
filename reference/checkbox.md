# Check box: how each system draws it

macOS calls it a checkbox, Windows a check box, GNOME a check button.

Checked on 2026-12-05, against libadwaita 1.10.0, WinUI `winui3/release/2.7.0` and the
Apple and Microsoft pages as they were that day. The values below are the ones in
`src/checkbox/look.rs`: change them together.

## macOS

Sources:

- [Apple HIG: Toggles](https://developer.apple.com/design/human-interface-guidelines/toggles),
  section on checkboxes: use. It gives **no sizes or colors** for the checkbox of macOS.
- [Apple Design Resources](https://developer.apple.com/design/resources/): the macOS UI
  kits for Figma and Sketch show the checkbox.

**No value here comes from a source.** They are estimates of the look of macOS 11 to 15,
with the regular size.

| Part | Estimate |
|---|---|
| Box | 14 px, radius 3 |
| Empty | white, border black 20%, shadow black 20% 0 0.5 1.5; dark white 16% |
| Empty, pressed | black 6% over white; dark white 22% |
| Marked | accent; pressed 10% darker |
| Mark | white, 10 px: a check mark with a line of 1.5 px, a dash of 6 by 1.75 px |
| Pointer | no change |
| Label | 6 px after the box, 13 px text in black or white 85% |
| Keyboard focus | the ring of [button.md](button.md), around the box |
| Disabled | the control at 50% over the window |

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
