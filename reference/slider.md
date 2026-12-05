# Slider: how each system draws it

macOS and Windows call it a slider; GNOME's is `GtkScale`.

Checked on 2026-12-05, against libadwaita 1.10.0, GTK 4.20.0, WinUI
`winui3/release/2.7.0` and Apple's macOS 27 UI kit. The values below are the
ones in `src/slider/look.rs`: change them together.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Sliders", "Content Area", "Standard", regular size, active window.
  Checked on 2026-12-05.
- [Apple HIG: Sliders](https://developer.apple.com/design/human-interface-guidelines/sliders):
  use. It gives no sizes or colors.

| Part | Value |
|---|---|
| Control | 24 px high |
| Track | 6 px, round ends; black 10%, dark white 10%; ends 8 px inside the control |
| Filled part | accent; pressed with black 8%, dark white 8% |
| Thumb | a capsule of 20 by 16 px, white, dark `#dedede` |
| Thumb's shadow | black 12%, 0.5 px down, blur 6 |
| Thumb's center | from 2 px inside one end of the track to 2 px inside the other |
| Pointer | no change |
| Disabled | the filled part black 2%, dark white 3%; the thumb as at rest, without shadow |
| Keyboard focus | the ring of [button.md](button.md), around the thumb |

Pressed, the thumb is a piece of Liquid Glass of 25 by 20 px around the same center. It is
imitated as [switch.md](switch.md#liquid-glass) says, without the kit's shadow.

Not as in the system:

- The glass bends and blurs nothing, and does not move like a drop.
- The kit lets the thumb reach 8 px past the ends of the track; here the track is inset
  from the control by that much, so the thumb stays inside.
- A disabled thumb has a line of black 10% in place of the shadow, so that it shows on a
  white window.
- The focus ring is not in the kit's slider.

## Windows 11

Sources:

- [`Slider_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Slider_themeresources.xaml):
  sizes, states and which color each part takes.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

| Part | Value |
|---|---|
| Control | 32 px high (`SliderHorizontalHeight`) |
| Track | 4 px, radius 2; `#72000000` / `#8BFFFFFF`, disabled `#51000000` / `#3FFFFFFF` |
| Filled part | the fills of the accent button of [button.md](button.md): rest, hover, pressed, disabled |
| Thumb | 22 px (18 px and a margin of -2), radius 10; `#FFFFFF` / `#454545` |
| Thumb's border | 1 px, as the border of a button, with its darker or lighter side |
| Dot | the color of the filled part; 10.32 px, 14 with the pointer over the thumb, 8.52 pressed, 14 disabled |
| Thumb's center | from 9 px past one side to 9 px before the other |
| Keyboard focus | around the whole control, 7 px past its sides (`FocusVisualMargin` -7,0), corners 4 |

The dot is the template's circle of 12 px at the scales 0.86 (rest), 1.167 (under the
pointer and disabled) and 0.71 (pressed). The comments in the template speak of 12, 14 and
10 px: they take 0.86 and 0.71 as scales of a 14 px circle, and 1.167 as one of 12 px.
Applied to the one circle of 12 px, they give the values of the table, which are used
here.

Not as in the source:

- The changes of state are not animated.
- No header, tick marks or value tooltip.

## GNOME (Adwaita)

Sources:

- [`_scale.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_scale.scss):
  sizes, shadows and the states.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the shares of the track's fills, the thumb's color, the disabled opacity.
- [`_drawing.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_drawing.scss):
  the focus ring.
- [`gtkrange.c`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.20.0/gtk/gtkrange.c):
  where the thumb goes in the track.

| Part | Value |
|---|---|
| Control | 28 px high: the track and 12 px above and below |
| Track | 4 px, round ends, 12 px from each side; text color 15%, 20% under the pointer and pressed |
| Filled part | accent; under 10% of the text color of the accent under the pointer and pressed |
| Thumb | 20 px; white, dark `#d2d2d2` (80% white over the view), white under the pointer and pressed |
| Around the thumb | a line of `rgb(0 0 6 / 10%)`, shadow `rgb(0 0 6 / 20%)` 0 2 4, none when disabled |
| Thumb's center | 2 px within the ends of the track: the thumb takes 4 px of it, with margins of -8 |
| Keyboard focus | 2 px ring right around the thumb, accent 50% |
| Disabled | the control at 50% over the window |

The text color is `rgb(0 0 6 / 80%)` in light and white in dark.

Not as in the source:

- libadwaita adjusts the lightness of the accent for the focus ring. Here the ring takes
  the accent as it is.
- No marks, value text or fine-tune mode, and the colors change at once.

## Everywhere

- The behavior is that of `gpui::base::Slider`: a press on the track moves the thumb
  there, the thumb drags, arrows move a step, Page Up and Page Down ten, Home and End to
  the ends. Whether each system does the same was not checked. macOS in particular may not
  give a slider the keyboard on a click.
- Dragging with a finger is the base's too. It was not tried, and shows no pressed state.
- A press gives the slider the keyboard. The focus ring shows only after a key.
- The slider is horizontal and has one thumb.
- A range of numbers that makes none is read as best it can be: a bound that is not
  finite as 0 or 100, a highest value below the lowest as the lowest, a value that is not
  a number as the lowest.
- Layouts that read right to left start the track on the right.
- A slider without `accessibility_label` has no name for a screen reader.
- No tooltip, and no look for high contrast.
- The disabled thumb of GNOME takes the color it would have over the window's
  background. On another surface it is a little off.
