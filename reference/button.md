# Button: how each system draws it

Windows and GNOME checked on 2026-12-04, against libadwaita 1.10.0 and WinUI
`winui3/release/2.7.0`; macOS on 2026-12-05, against Apple's macOS 27 UI kit. The values
below are the ones in `src/look.rs`: change them together.

This file holds links, not pictures: screenshots of the systems have no license that
lets this repository distribute them.

"Accent" is the theme's `primary` color, which an application sets from the system.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, from [Apple Design Resources](https://developer.apple.com/design/resources/),
  page "Buttons", "Content Area", "Bordered" and "Bordered Default", regular size,
  active window. Checked on 2026-12-05.
- [Apple HIG: Buttons](https://developer.apple.com/design/human-interface-guidelines/buttons):
  roles and use. It gives no sizes or colors.

| Property | Value |
|---|---|
| Height, radius, border | 24 px, 6 px, none |
| Text, side padding | 13 px medium, 16 px |
| Rest, light | black 8%, text `#363636` |
| Rest, dark | white 7%, text white |
| Hover | as rest |
| Pressed | light black 16%, dark white 16% |
| Disabled | light black 4%, text black 25%; dark white 4%, text white 25% |
| Primary | accent, the theme's text color on it |
| Primary pressed | accent with black 15%, dark with white 10% |
| Primary disabled | accent 40%, text 50% |
| Focus | 3.5 px ring outside, accent 25%, its inner 1 px 15% more |

Not as in the system:

- The kit has no icon in a push button and no small gap: 14 px icon, 12 px padding and
  4 px between icon and label are estimates.
- The kit rounds corners continuously (a squircle); GPUI rounds them as circles.
- The kit blends some colors ("plus darker", "plus lighter"); here they are laid over
  as usual.
- A primary button at rest has no 3% shade over the accent, and the light disabled one
  is not faded a second time as a whole.
- The focus ring is the kit's "Global/Focus Ring" style.
- Text is in the application's font, not SF Pro.

## Windows 11

Sources:

- [Microsoft Learn: Buttons](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/buttons):
  pictures and use.
- [Fluent 2: Button](https://fluent2.microsoft.design/components/web/react/core/button/usage):
  the design system (its web values differ from WinUI).
- [`Button_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Button_themeresources.xaml):
  which color each state takes, padding, border, font.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values (`#AARRGGBB`) and the elevation borders.
- [`CornerRadius_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/CornerRadius_themeresources.xaml):
  `ControlCornerRadius` 4.

Geometry: radius 4, border 1, padding 11,5,11,6 (32 px high), text 14 px regular, icon 16 px.

Standard button (fill / text / border):

| State | Light | Dark |
|---|---|---|
| Rest | `#B3FFFFFF` / `#E4000000` / `#0F000000`, bottom `#29000000` | `#0FFFFFFF` / `#FFFFFF` / `#12FFFFFF`, top `#18FFFFFF` |
| Hover | `#80F9F9F9` / as rest / as rest | `#15FFFFFF` / as rest / as rest |
| Pressed | `#4DF9F9F9` / `#9E000000` / `#0F000000` | `#08FFFFFF` / `#C5FFFFFF` / `#12FFFFFF` |
| Disabled | `#4DF9F9F9` / `#5C000000` / `#0F000000` | `#0BFFFFFF` / `#5DFFFFFF` / `#12FFFFFF` |

Accent button:

| State | Light | Dark |
|---|---|---|
| Rest fill | accent dark 1 | accent light 2 |
| Hover, pressed fill | rest at 90%, 80% | rest at 90%, 80% |
| Text, pressed text | `#FFFFFF`, `#B3FFFFFF` | `#000000`, `#80000000` |
| Border, bottom edge | `#14FFFFFF`, `#66000000` | `#14FFFFFF`, `#23000000` |
| Pressed border | none | none |
| Disabled fill, text | `#37000000`, `#FFFFFF` | `#28FFFFFF`, `#87FFFFFF` |

Focus (both): 2 px outer ring and 1 px inner ring, 3 px past the button
(`FocusVisualMargin` -3). Light `#E4000000` and `#B3FFFFFF`; dark `#FFFFFF` and `#B3000000`.

Not as in the source:

- Windows derives "accent dark 1" and "accent light 2" from the system accent. Here
  they are estimates: the accent with 90% of its lightness, and mixed with 40% white.
- The elevation border is a gradient in WinUI. GPUI draws one border color, so the
  darker (or lighter) edge is a second line over the border.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Buttons](https://developer.gnome.org/hig/patterns/controls/buttons.html):
  use.
- [libadwaita: Style Classes](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/style-classes.html):
  pictures; "Suggested Action" is our primary button.
- Pictures of the suggested button:
  [light](https://github.com/GNOME/libadwaita/blob/1.10.0/doc/images/buttons-suggested-action.png),
  [dark](https://github.com/GNOME/libadwaita/blob/1.10.0/doc/images/buttons-suggested-action-dark.png).
- [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_buttons.scss):
  sizes and the colors of the states.
- [`_common.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_common.scss):
  radius 9 px.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  window text color, focus color, disabled opacity.
- [`_drawing.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_drawing.scss):
  the focus ring.

Geometry: radius 9, at least 24 px plus 5 px padding above and below (34 px high), side
padding 17 px (9 px with an icon and text, 5 px with an icon alone), 4 px between icon
and text plus 2 px on each side of the label, bold, icon 16 px. The text size is GNOME's
default, 11 pt (14.67 px), unless the application gives the user's size with
`set_adwaita_text_size`.

The window text color is `rgb(0 0 6 / 80%)` in light and white in dark.

| State | Standard | Suggested (primary) |
|---|---|---|
| Rest | text color at 10% | accent |
| Hover | at 15% | accent under 10% of the button's text color |
| Pressed | at 30% | accent under `rgb(0 0 6 / 20%)` |
| Disabled | whole button at 50% opacity | whole button at 50% opacity |
| Focus | 2 px ring inside the edge, accent 50% | 2 px ring, 1 px outside the edge |

Not as in the source:

- libadwaita adjusts the lightness of the accent for the focus ring (`--accent-color`).
  Here the ring takes the accent as it is.
- libadwaita animates the background for 200 ms. Here it changes at once.

## Everywhere

- The tooltip: [tooltip.md](tooltip.md).
