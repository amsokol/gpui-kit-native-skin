# NumberInput: how each system draws it

A field for a number with two buttons that step it. macOS puts a stepper beside a text
field, Windows calls it a number box, GNOME a spin button.

All checked on 2026-12-07, against libadwaita 1.10.0, WinUI `winui3/release/2.7.0` and
Apple's macOS 27 UI kit. The values below are the ones in `src/number_input/look.rs`:
change them together. The field itself is that of [input.md](input.md); only what differs
is given here.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Steppers", "Content Area", regular size.
- [Apple HIG: Steppers](https://developer.apple.com/design/human-interface-guidelines/steppers):
  use, and a stepper beside the field it changes. It gives no sizes or colors.

| Part | Light | Dark |
|---|---|---|
| Stepper | 20 by 24 px: up over down, 12 px each | the same |
| Fill: rest, pressed, disabled | black 8%, 16%, 4% | white 7%, 16%, 4% |
| Chevrons | black 85%, disabled 25% | white, disabled 25% |
| Line between the halves | 14 by 1 px, black 15% (`#d9d9d9`, plus-darker) | white 15% (`#262626`, plus-lighter) |
| Pointer | no change | no change |

The kit's stepper has no Liquid Glass but in its "Over-glass" variants, for a stepper on
glass, which this is not.

Estimates, which the kit doesn't give:

- 4 px between the field and the stepper.
- Corners of 6 px, those of a button.
- The chevrons' shape: the kit writes them as SF Symbols, which are Apple's font.

## Windows 11

Sources:

- [Microsoft Learn: Number box](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/number-box):
  pictures and use.
- [`NumberBox.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/main/controls/dev/NumberBox/NumberBox.cpp),
  `UpdateSpinButtonEnabled`: the buttons are enabled while the value is below the maximum
  and above the minimum, and both while wrapping is on (or when invalid values are kept);
  and both disabled when it is not a number.
- [`NumberBox.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/NumberBox/NumberBox.xaml):
  the inline spin buttons, their size and margins.
- [`TextBox_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/TextBox_themeresources.xaml)
  and [`RepeatButton_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/RepeatButton_themeresources.xaml):
  which color each state takes.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

The buttons are those of `SpinButtonPlacementMode.Inline`.

| Part | Light | Dark |
|---|---|---|
| Buttons | 32 by 24 px, radius 4, up then down, 4 px from the field's edges | the same |
| Fill: rest, hover, pressed | none, `#09000000`, `#06000000` | none, `#0FFFFFFF`, `#0AFFFFFF` |
| Chevrons, 12 px: rest and hover, pressed | `#9E000000`, `#72000000` | `#C5FFFFFF`, `#87FFFFFF` |
| Disabled: fill, chevrons | `#4DF9F9F9`, `#5C000000` | `#0BFFFFFF`, `#5DFFFFFF` |

Not as in the source:

- The chevrons are drawn here, not taken from the Segoe Fluent Icons font.
- WinUI's default places no buttons (`Hidden`); here they are shown unless
  `stepper(false)`.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Spin buttons](https://developer.gnome.org/hig/patterns/controls/spin-buttons.html):
  use.
- [`_spin-button.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_spin-button.scss):
  sizes, padding and the lines.
- [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_buttons.scss)
  and [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the padding of a button with an icon, and the fills under the pointer.
- [`gtkspinbutton.c`](https://gitlab.gnome.org/GNOME/gtk/-/blob/main/gtk/gtkspinbutton.c),
  `update_buttons_sensitivity`: a button is insensitive at its end of the range, unless
  the spin button wraps.

| Part | Value |
|---|---|
| Field | that of an entry, 6 px to the text |
| Buttons | down, then up, as high as the field; 33 px wide with the line |
| Line before each | 1 px, the text color at 10% |
| Fill: rest, hover, pressed | none, the text color at 7%, 16% |
| Glyphs, 16 px | a minus and a plus, the text's color |
| Disabled | all at 50% |

Not as in the source:

- The plus and minus are drawn here, not taken from the icon theme.

## Everywhere

- GPUI Kit's `NumberInput` behaves: Up and Down step the value, the state's `step`,
  `min` and `max` bound it, and a screen reader meets a spin button with its number.
- The value is clamped to its range when it is stepped and when the field loses focus.
- The buttons take no focus: the field keeps it, and gets it when one is pressed.
- At the end of the range the button that cannot move the value is disabled, in the skins
  of Windows and GNOME: the one that adds at the `max`, the one that takes away at the
  `min`. Not on the Mac: no source says that `NSStepper` does. GPUI Kit's own buttons do
  this since 0.13, but the library draws its own, and the state keeps its `min` and
  `max` to itself, so the field is told them with `min` and `max`, as well as the state.
  The check is GPUI Kit's `step_value`, so an empty field has its button that takes away
  disabled and the one that adds enabled, as in GPUI Kit's; `NumberBox` disables both.

Not as in the systems, as GPUI Kit's control has none of these:

- Holding a button steps once, not again and again.
- The wheel and Page Up and Page Down step nothing.
