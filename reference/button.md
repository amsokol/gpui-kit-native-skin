# Button: how each system draws it

Checked on 2026-12-04, against libadwaita 1.10.0, WinUI `winui3/release/2.7.0` and the
Apple pages as they were that day. The values below are the ones in `src/look.rs`:
change them together.

This file holds links, not pictures: screenshots of the systems have no license that
lets this repository distribute them.

"Accent" is the theme's `primary` color, which an application sets from the system.

## macOS

Sources:

- [Apple HIG: Buttons](https://developer.apple.com/design/human-interface-guidelines/buttons),
  section "macOS, Push buttons": roles and use. It gives **no sizes, colors or pictures
  of the states** of a macOS push button.
- [Apple Design Resources](https://developer.apple.com/design/resources/): the macOS UI
  kits for Figma and Sketch show every state.

**No value in this table comes from a source.** They are estimates of the look of
macOS 11 to 15 (not of the Liquid Glass of macOS 26), to be checked against a Mac or
the UI kit.

| Property | Estimate |
|---|---|
| Height, radius | 22 px, 6 px |
| Text, side padding, icon | 13 px regular, 12 px, 14 px |
| Rest, light | white, text black 85%, border black 10%, shadow |
| Rest, dark | `#636366`, text white 85%, no border, shadow |
| Hover | as rest |
| Pressed | light `#e5e5e5`, dark `#7c7c80` |
| Primary | accent, the theme's text color on it; pressed 15% darker |
| Focus | 3 px ring outside, accent 50% |
| Disabled | whole button at 50% opacity |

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
