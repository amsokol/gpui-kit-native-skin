# Scrollbar: how each system draws it

The bar that shows how far a text has scrolled. So far only `Textarea` has it; the
library has no scrollbar or scrolling area for the application's own elements.

All checked on 2026-12-05, against libadwaita 1.10.0 and WinUI `winui3/release/2.7.0`.
The values below are the ones in `src/scroll/look.rs`: change them together.

All three systems lay a thin bar over the content, which hides when nothing scrolls.
GPUI Kit's `Scrollbar` does that and answers the pointer; the library gives it shapes and
colors.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Scrollbars".
- [Apple HIG: Scroll views](https://developer.apple.com/design/human-interface-guidelines/scroll-views):
  use. It gives no sizes or colors.

| Part | Light | Dark |
|---|---|---|
| Strip along the edge | 12 px | the same |
| Thumb | 6 px, 3 px from the edge, round ends, black 50% | white 55% |
| Shortest thumb | 24 px | the same |

The kit gives no shortest thumb: 24 px is an estimate.

## Windows 11

Sources:

- [Microsoft Learn: Scroll controls](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/scroll-controls):
  pictures and use.
- [`ScrollBar_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/ScrollBar_themeresources.xaml):
  sizes, the transparent stroke that narrows the thumb, and which color it takes.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

| Part | Light | Dark |
|---|---|---|
| Strip along the edge | 12 px | the same |
| Thumb | 2 px, under the pointer 6, radius 3, `#72000000` | `#8BFFFFFF` |
| Shortest thumb | 30 px | the same |

Not as in the system:

- The thin thumb is 3 px from the edge, where the wide one is, not 1 px.
- No arrows at the ends, and no acrylic strip under the wide thumb.

## GNOME (Adwaita)

Sources:

- [`_scrolling.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_scrolling.scss):
  the overlay scrollbar.

| Part | Value |
|---|---|
| Strip along the edge | 12 px |
| Thumb | 3 px, under the pointer 8, round ends, 4 px from the edge |
| Colors | the text at 20%, under the pointer 40%, dragged 60% |
| Shortest thumb | 40 px |

Not as in the source:

- The wide thumb stays 4 px from the edge; libadwaita moves it to 8.
- No strip under the thumb with the pointer on it, and no line around the thumb.

## Everywhere

- The thumb widens with the pointer on it, not merely near it in the strip: GPUI Kit's
  scrollbar gives the strip the thumb's resting shape.
- When it shows, for how long and how it fades come from GPUI Kit's theme
  (`scrollbar_mode`), not from the system. With `Always` it stays.
- A theme with no rounded corners gives square thumbs.
