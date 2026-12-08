# ListBox: how each system draws it

`ListBox` is a list in a frame with one row chosen, and `ListRow` a row of it: a table on
macOS, a `ListView` on Windows and a framed list on GNOME.

Checked on 2026-12-08. The values are the ones in `src/list_box/look.rs`: change them
together.

## Sources

- macOS: the [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052)
  has no table, so the colors are `AppKit`'s system colors by name, written down from
  memory, and every size is an estimate.
- `WinUI` 2.7.0:
  [`ListViewItem_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/ListViewItem_themeresources.xaml)
  (the rows) and
  [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml)
  (the colors).
- GTK 4.20.0,
  [`gtkscrolledwindow.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtkscrolledwindow.c):
  `has-frame` adds the style class `.frame`.
- libadwaita 1.10.0:
  [`_lists.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_lists.scss),
  [`_misc.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_misc.scss)
  (`.frame`) and
  [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss).

## What each skin draws

| Part | macOS | Windows 11 | GNOME |
|---|---|---|---|
| Frame | `controlBackgroundColor`, a line of 10%, corners of 6 (estimate) | `CardBackgroundFillColorDefault`, border of `CardStrokeColorDefault`, corners of 8 (estimate) | `--view-bg-color`, a border of 15% of the text's color, square corners |
| Row, title alone | 24 (estimate) | 36 in a slot of 40 | 54 (50 and the row's padding of 2) |
| Row with a description | 40 (estimate) | 52 in a slot of 56 (estimate) | 56 |
| Around a row | 5 at the sides, corners of 5 (estimate) | 4 at the sides, 2 above and below, corners of 4 | nothing |
| Text starts | 8 in the row (estimate) | 16 from the list's side | 14 |
| Title, description | 13, 11 | 14, 12 in `TextFillColorSecondary` | GNOME's text size, smaller at 55% |
| Icon | 16, 8 before the text (estimate) | 16, 12 before the text (estimate) | 16, 12 before the text |
| Chosen row | the accent with white text while the list has the focus, else `unemphasizedSelectedContentBackgroundColor` | `SubtleFillColorSecondary` and a bar of 3 by 16 in the accent | the accent at 25%, 32% under the pointer, 39% pressed |
| Under the pointer, pressed | no change | `SubtleFillColorSecondary` and `Tertiary`; the chosen row the other way round | 4% and 8% of the text's color |
| Keyboard focus | the color of the chosen row alone | the button's ring around the chosen row (estimate) | 2 px of the accent inside the row |

The sizes of Windows' rows with a description and of its icons are estimates: `ListView`
leaves a row's content to the application. The margins around a row's background are
`ListViewItemPresenter`'s, which is not in these files.

## Behavior

- `gpui::base`'s tree behaves, as for the `Sidebar`: a click chooses, the arrows Up and
  Down move the choice and stop at the ends, and Tab reaches the list and leaves it.
- With nothing chosen, Down chooses the first row and Up the last. The tree alone would
  choose the second on Down.
- With nothing chosen, the keyboard's ring is on the first row, as GTK and `WinUI` draw it
  (macOS: no ring).
- All rows are of one height. A title or a description that does not fit ends in "…".
- Right to left, the icon and Windows' bar are on the right and the text is set right.

## Where it differs from the systems

- Home, End, Page Up and Page Down do nothing, and typing does not search.
- No row can be disabled, and only one can be chosen.
- A screen reader is told of a tree, with each row's title but not its description.
- A row the application chooses is not scrolled into view.
- No Liquid Glass: macOS' tables are flat.
