# Breadcrumb: how each system draws it

macOS calls it a path control, Windows a breadcrumb bar. GNOME has a path bar in Files,
but no such widget in GTK or libadwaita.

Checked on 2026-12-05, against libadwaita 1.10.0, GNOME Files (nautilus) 49.0, WinUI
`winui3/release/2.7.0` and the Apple and Microsoft pages as they were that day. The
values below are the ones in `src/breadcrumb/look.rs`: change them together.

## macOS

Sources:

- [Apple HIG: Path controls](https://developer.apple.com/design/human-interface-guidelines/path-controls):
  use. It gives **no sizes or colors**.

**No value here comes from a source.** Apple's macOS 27 UI kit, where the library takes
its other Mac values from, has no path control (looked on 2026-12-05). These are
estimates.

| Part | Estimate |
|---|---|
| Item | 20 px high, 2 px left and right of 13 px text, radius 4 |
| Separator | a chevron of 10 px, 4 px from the items |
| Text | the last item black or white 85%; the others black 50%, dark white 55% |
| Pointer | no change; pressed, the color of the last item |
| Keyboard focus | the ring of [button.md](button.md), around the item |

Not as in the system:

- No icons of folders and disks, and long names are not shortened.

## Windows 11

Sources:

- [Microsoft Learn: BreadcrumbBar](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/breadcrumbbar):
  pictures and use.
- [`BreadcrumbBar_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/Breadcrumb/BreadcrumbBar_themeresources.xaml):
  which color each state takes, the chevron's size and padding.
- [`BreadcrumbBar.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/Breadcrumb/BreadcrumbBar.xaml):
  the item's padding, line height and focus margin.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

Geometry: items of 14 px text on a line of 20 px, padding 1 px left and right and 3 px
above and below; a chevron of 12 px with 2 px on each side; corners
`ControlCornerRadius`, 4 px.

Every item is written alike (light / dark):

| State | Text |
|---|---|
| Rest | `#E4000000` / `#FFFFFF` |
| Hover | `#9E000000` / `#C5FFFFFF` |
| Pressed | `#72000000` / `#87FFFFFF` |
| Disabled | `#5C000000` / `#5DFFFFFF` |

The chevron has the color of rest. Focus: the ring of [button.md](button.md) around the
item, which ends 3 px outside it (`FocusVisualMargin` -3).

Not as in the source:

- The chevron is the library's own shape, not the glyph of Segoe Fluent Icons.
- The last item is plain text. WinUI lets it be clicked.
- A long path does not fold into an ellipsis with a flyout.

## GNOME (Adwaita)

Sources:

- [`style.css` of Files](https://github.com/GNOME/nautilus/blob/49.0/src/resources/style.css):
  `#NautilusPathBar` and `#NautilusPathButton`: the bar, the buttons' margin and radius.
- [`nautilus-pathbar.c`](https://github.com/GNOME/nautilus/blob/49.0/src/nautilus-pathbar.c):
  the "/" between folders, bold labels, which of them are dimmed.
- [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_buttons.scss):
  a button's side padding, minimum height and fills.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  `--dim-opacity`.
- [`_drawing.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_drawing.scss):
  the focus ring.

| Part | Value |
|---|---|
| Bar | text color at 10%, radius 9, 3 px around the items |
| Item | 10 px left and right of bold 11 pt text, radius 7, no fill |
| Separator | "/" in regular weight, dimmed to 55%, 3 px from the items |
| Text | the last item in the text color, the others at 55% of it |
| Hover | the text color, on a fill of it at 15% |
| Pressed | as hover, the fill at 30% |
| Keyboard focus | 2 px ring inside the item, accent 50% |

The text color is `rgb(0 0 6 / 80%)` in light and white in dark.

Estimates:

- The items are 28 px high, which makes the bar 34 px, as high as a button. The
  stylesheet gives a minimum of 24 px, and the header bar stretches it.
- A disabled item is at half of the dimmed text. Files has none.

Not as in the source:

- No icons of places, no menu of the current folder, and a long path does not scroll.
- libadwaita adjusts the lightness of the accent for the focus ring. Here the ring takes
  the accent as it is.
- libadwaita animates the colors. Here they change at once.

## Everywhere

- The last item is the page shown and is no link. Neither is an item without a handler.
- A screen reader hears a navigation, with links.
