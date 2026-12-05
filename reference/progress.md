# Progress bar: how each system draws it

macOS calls it a progress indicator, Windows and GNOME a progress bar
(`GtkProgressBar`).

Checked on 2026-12-05, against libadwaita 1.10.0, GTK 4.20.0, WinUI
`winui3/release/2.7.0` and Apple's macOS 27 UI kit. The values below are the
ones in `src/progress/look.rs`: change them together.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Progress Indicators", "Content Area", linear, regular size, active
  window. Checked on 2026-12-05.
- [Apple HIG: Progress indicators](https://developer.apple.com/design/human-interface-guidelines/progress-indicators):
  use. A bar fills from the leading side, and macOS also has an indeterminate bar.

| Part | Value |
|---|---|
| Control | 10 px high, round ends |
| Track | the whole control; black 6%, dark white 8%; a line of half a pixel, black 7%, dark white 4% |
| Filled part | accent |
| Indeterminate | a bar of 60% of the width, whole at its front and fading to nothing at its back |

An estimate, which the kit, being still pictures, doesn't give: the bar crosses from the
start to the end in 1 s, again and again; at the ends it is shorter while it comes in and
goes out. How a Mac really moves it was not looked at.

## Windows 11

Sources:

- [`ProgressBar_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/ProgressBar/ProgressBar_themeresources.xaml):
  sizes and which color each part takes.
- [`ProgressBar.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/ProgressBar/ProgressBar.xaml):
  the template and the key frames of the indeterminate state.
- [`ProgressBar.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/ProgressBar/ProgressBar.cpp):
  the widths of the moving bars and where they start and end.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

| Part | Value |
|---|---|
| Control | 3 px high (`ProgressBarMinHeight`) |
| Track | 1 px in the middle, radius 0.5; `#72000000` / `#8BFFFFFF` |
| Filled part | 3 px, radius 1.5; the fill of the accent button of [button.md](button.md) |
| Indeterminate | no track; two bars, a round of 2 s, key spline 0.4,0.0 0.6,1.0 |
| First bar | 40% wide, from -40% to 120% in 0 to 1.5 s |
| Second bar | 60% wide, at -90% until 0.75 s, then to 99.6% at 2 s |

Places are the left side of a bar in widths of the control. A bar past an end of the
control is cut off there with a flat end: the template clips to a rectangle too
(`ClipRect` in `ProgressBar.cpp`).

Not as in the source:

- A new value shows at once; the template slides to it.
- No paused or error state.

## GNOME (Adwaita)

Sources:

- [`_progress-bar.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_progress-bar.scss):
  sizes, radius, and no filled part at 0.
- [`_scale.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_scale.scss):
  the trough and the filled part, which it shares with a scale.
- [`gtkprogressbar.c`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.20.0/gtk/gtkprogressbar.c):
  the bar that goes to and fro.

| Part | Value |
|---|---|
| Control | 8 px high, round ends |
| Track | the whole control; text color 15%, as the track of [slider.md](slider.md) |
| Filled part | accent |
| Indeterminate | a bar of a fifth of the width goes to the end and back (`activity_blocks` 5) |
| Speed | 1 s each way, **an estimate** |

GTK moves the bar when the application calls `gtk_progress_bar_pulse`, so its speed is
the application's. The estimate is GTK's step of 0.1 with a call every 100 ms.

Not as in the source:

- No text in or beside the bar, and no thin `osd` kind.
- libadwaita fades a disabled bar. This one has no disabled state.

## Everywhere

- `gpui::base::Progress` tells assistive technologies the value from 0 to 100, and none
  while the bar is indeterminate. This was not tried with a screen reader.
- A progress bar takes no input and no keyboard focus.
- Where the application asks for reduced motion (`App::reduce_motion`), one bar of the
  indeterminate state stands in the middle. This is the library's choice: what each system
  does then was not checked, and Apple's page asks to keep an indicator moving.
- While a bar moves, the window draws its view again on every frame.
- The bar is horizontal. Layouts that read right to left fill it from the right, and its
  bars move the other way.
- A progress bar without `accessibility_label` has no name for a screen reader.
- No circular kind, and no look for high contrast.
