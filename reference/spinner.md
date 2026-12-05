# Spinner: how each system draws it

macOS calls it a spinning progress indicator (`NSProgressIndicator`), Windows a progress
ring (`ProgressRing`), GNOME a spinner (`AdwSpinner`).

Checked on 2026-12-05, against libadwaita 1.10.0, GTK 4.20.0, WinUI
`winui3/release/2.7.0` and the Apple page as it was that day. The values below are the
ones in `src/spinner/look.rs`: change them together.

## macOS

Sources:

- [Apple HIG: Progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators):
  use. It gives **no sizes, colors or timing**.

**No value here comes from a source.** They are estimates of the look of macOS 11 to 15,
with the regular size.

| Part | Estimate |
|---|---|
| Size | 32 px; no least size |
| Shape | 12 spokes with round ends, 9% of the size wide, from 28% to 45.5% of it away from the center |
| Color | black, dark white |
| Fading | from 60% for the brightest spoke down to 16% for the one it takes next |
| Motion | the brightest spoke goes clockwise, a spoke at a time, 1 s a turn |

## Windows 11

Sources:

- [`ProgressRing.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/ProgressRing/ProgressRing.xaml):
  the sizes.
- [`ProgressRing_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/ProgressRing/ProgressRing_themeresources.xaml):
  the colors.
- [`ProgressRingIndeterminate.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/ProgressRing/AnimatedVisuals/ProgressRingIndeterminate.cpp):
  the shape and the motion, generated from a Lottie animation.
- [`ProgressRing.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/ProgressRing/ProgressRing.cpp):
  plays the whole animation in a loop (`PlayAsync(0, 1, true)`).

| Part | Value |
|---|---|
| Size | 32 px, at least 16 |
| Arc | a circle of radius 35 and a line of 7.5 with round ends, in a box of 80 |
| Color | the fill of the accent button of [button.md](button.md); no track |
| Motion | a round of 2 s; the circle turns 900° at an even speed |
| Length | the front runs ahead to half of the circle in the first second, the back catches up in the second |

The source eases with a cubic Bézier of (0.167, 0.167) and (0.833, 0.833), which is a
straight line, so there is no easing here.

Not as in the source, or not checked:

- `ProgressRingStrokeThickness` is 4, but the animation does not read it: the line
  follows the size, 3 px at 32.
- Where on the circle the source's path begins, and which way it runs, was not checked.
  Here it begins at 3 o'clock, which only shifts the whole motion, and runs clockwise,
  as the circle turns. Were it the other way, the arc would grow from its other end.

## GNOME (Adwaita)

Sources:

- [`adw-spinner.c`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-spinner.c):
  the sizes and the role.
- [`adw-spinner-paintable.c`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-spinner-paintable.c):
  the drawing and the motion.
- [`gskcontour.c`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.20.0/gsk/gskcontour.c):
  a circle starts at 3 o'clock and goes clockwise.
- [`_spinner.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_spinner.scss):
  a disabled spinner fades.

| Part | Value |
|---|---|
| Size | 16 px, at least 16 |
| Ring | radius half the size, 32 at most; the line a quarter of that radius, round ends |
| Track | the whole circle in the color at 15% |
| Arc | the color of the window's text, from 0.015π to 0.9π long |
| Motion | `get_arc_start` and `get_arc_end` as in the source; the angle under them turns once in 1.2 s, and all repeats after 53 turns |

As in the source, where each of its shorter cycles ends, the shortest arc steps forward
by its own length, about 3°.

Not as in the source:

- libadwaita fades a disabled spinner. This one has no disabled state.
- libadwaita draws in the color of the text around the spinner. This one takes the color
  of the window's text: on a colored surface, give it one with `Spinner::color`.

## Everywhere

- The root is `gpui::base::Progress` without a value: assistive technologies hear a
  progress indicator. This was not tried with a screen reader.
- A spinner takes no input and no keyboard focus.
- Where the application asks for reduced motion (`App::reduce_motion`), the spinner
  stands: the spokes with the first one brightest, the Windows arc at its longest (the
  library's choice), the GNOME arc as libadwaita draws it without an animation.
  libadwaita itself keeps its spinner turning when the system's animations are off,
  and Apple's page asks to keep an indicator moving.
- While it turns, the window draws its view again on every frame.
- It turns clockwise in layouts of either direction. What each system does in one that
  reads right to left was not checked.
- A color of its own (`Spinner::color`) takes the place of the spokes' or the arc's
  color, and the GNOME track follows it.
- A spinner without `accessibility_label` has no name for a screen reader.
- No amount done, no `busy` state and no look for high contrast.
