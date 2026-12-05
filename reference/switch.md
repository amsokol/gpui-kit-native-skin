# Switch: how each system draws it

macOS calls it a switch, Windows a toggle switch, GNOME a switch.

Checked on 2026-12-05, against libadwaita 1.10.0, GTK 4.20.0, WinUI
`winui3/release/2.7.0`, Apple's macOS 27 UI kit and the Microsoft pages as they were
that day. The values below are the ones in `src/switch/look.rs`: change them together.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Toggles - Switches", "Content Area", regular size, active window.
  Checked on 2026-12-05.
- [Apple HIG: Toggles](https://developer.apple.com/design/human-interface-guidelines/toggles):
  use. It gives no sizes or colors.

| Part | Value |
|---|---|
| Track | 54 by 24 px, round ends |
| Thumb | a capsule of 32 by 20 px, 2 px from the edge; white, dark white 85% |
| Thumb's shadow | black 5%, 3 px down, blur 36 |
| Off | black 10%, pressed 19%; dark white 10%, pressed 19% |
| On | accent; pressed with black 8%, dark white 8% |
| Pointer | no change |
| Label | 13 px medium, `#363636`, dark white |
| Keyboard focus | the ring of [button.md](button.md), around the track |

Estimates, which the kit doesn't give:

- 8 px between the track and the label.
- Disabled: the control at 50% over the window. The kit draws its disabled switch as the
  one at rest.

### Liquid Glass

While the mouse is pressed on the switch, the thumb is a piece of glass of 50 by 31 px
around the center it had at rest. The slider's thumb is the same glass, at its size.
GPUI can neither blur nor bend what lies under an element, and has no blend modes, so
the glass is imitated (`src/glass.rs`):

| Layer of the kit | Here |
|---|---|
| Glass: distortion 0.12, chromatic aberration 0.4, depth 0.4 | not drawn: the knob is clear |
| Inner shadows, plus lighter `#666666`, 0 ±4, blur 0.5, spread -4 | white 40% |
| Inner shadows, plus lighter `#171717`, 0 ±1, spread -0.25 | white 9% |
| Inner shadow, plus darker `#f2f2f2`, 0 20, blur 20, spread -20 | black 5% |
| Inner shadows, plus lighter `#333333`, 0 ±40, blur 10, spread -40 | white 20% |
| Rim outside, 1 px, plus darker `#d9d9d9`; dark black 20% | black 15%; dark black 20% |
| Rim outside, 0.5 px, white 45% (light only) | the same, over the first |
| Shadow: a line of 1 px, blur 3, 9 px lower (slider: 7 px, at 50%) | not drawn (below) |

A plus-lighter gray is taken as white of that share, and a plus-darker gray as black of
what it lacks to white: estimates, close where the share is small.

The kit shows the glass in its pressed state only. When the system lets go of it, and
whether the keyboard shows it, was not found: here it shows while the mouse is down, and
the white thumb then slides to its place.

Neither glass has a shadow (the owner): seen sharp through clear glass, it looked like a
second knob.

Not as in the system:

- The glass bends and blurs nothing, and does not move like a drop.
- The disabled thumb takes the color it would have over the window's background. On another
  surface it is a little off.
- The thumb cannot be dragged.

## Windows 11

Sources:

- [Microsoft Learn: Toggle switches](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/toggles):
  pictures and use. It gives no sizes or colors.
- [`ToggleSwitch_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/ToggleSwitch_themeresources.xaml):
  sizes, states and which color each part takes.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

Geometry: track 40 by 20 with round ends; thumb 12 px, 14 px under the pointer, 17 by 14
pressed; label 12 px after the track, 14 px text.

Off (light / dark):

| State | Fill | Border, 1 px | Thumb |
|---|---|---|---|
| Rest | `#06000000` / `#19000000` | `#72000000` / `#8BFFFFFF` | `#9E000000` / `#C5FFFFFF` |
| Hover | `#0F000000` / `#0BFFFFFF` | as rest | as rest |
| Pressed | `#18000000` / `#12FFFFFF` | as rest | as rest |
| Disabled | none | `#37000000` / `#28FFFFFF` | `#5C000000` / `#5DFFFFFF` |

On, the track has no border and takes the colors of the accent button of
[button.md](button.md): its fill at rest, hover, pressed and disabled, and its text color
for the thumb.

The label is `#E4000000` / `#FFFFFF`, disabled `#5C000000` / `#5DFFFFFF`.

Focus: the ring of [button.md](button.md) around the whole control, label included, 7 px
past its sides and 8 px above and below (`FocusVisualMargin` -7,-3 around an area that is
5 px higher than the track on each side). Its corners follow `ControlCornerRadius`, 4 px,
as the button's ring does.

Not as in the source:

- The thumb is centered in its place. WinUI sets it 0.5 px off.
- The label is the one of GPUI Kit's switch. There is no header above the control, and no
  "On" and "Off" texts.
- The control is as high as its track, not 40 px with a minimum width of 154 px.
- The thumb cannot be dragged. The changes of state are not animated as in WinUI.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Switches](https://developer.gnome.org/hig/patterns/controls/switches.html):
  use.
- [`_switch.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_switch.scss):
  radius, padding, thumb, shadow and the colors of the states.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the shares of the track's fills, the thumb's color, the disabled opacity.
- [`_drawing.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_drawing.scss):
  the focus ring.
- [`gtkswitch.c`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.20.0/gtk/gtkswitch.c):
  twice as wide as the thumb, and the padding.

| Part | Value |
|---|---|
| Track | 46 by 26 px, round ends |
| Thumb | 20 px, 3 px from the edge, shadow `rgb(0 0 6 / 20%)` 0 2 4, none when disabled |
| Off | text color at 15%, 20% under the pointer, 25% pressed |
| Thumb off | white, dark `#d2d2d2` (80% white over the view); white under the pointer and pressed |
| On | accent; under 10% of the text color of the accent, pressed under `rgb(0 0 6 / 20%)`; thumb white |
| Keyboard focus | 2 px ring, 1 px outside the track, accent 50% |
| Disabled | the control at 50% over the window |

The text color is `rgb(0 0 6 / 80%)` in light and white in dark.

Not as in the source:

- libadwaita fades the disabled switch as one picture. GPUI fades each part, so the thumb
  takes the color that fade gives over the window's background. On another surface it is a
  little off.
- GTK's switch has no label: GNOME puts the name of a setting at the other end of its
  row. The label here, 12 px after the track in 11 pt, is an estimate.
- No on and off shapes (`gtk-show-status-shapes`), and the thumb cannot be dragged.
- libadwaita adjusts the lightness of the accent for the focus ring. Here the ring takes
  the accent as it is.
- libadwaita animates the colors. Here they change at once.

## Everywhere

- The thumb slides with the spring of GPUI Kit's theme, not with the system's animation.
- A click on the label switches too.
- Space and Enter switch, as GPUI clicks the focused element. Whether each system's own
  switch takes Enter was not checked.
- The tooltip: [tooltip.md](tooltip.md).
