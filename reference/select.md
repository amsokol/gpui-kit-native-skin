# Select: how each system draws it

macOS calls it a pop-up button, Windows a combo box, GNOME a drop-down.

Windows and GNOME checked on 2026-12-04, against libadwaita 1.10.0 and WinUI
`winui3/release/2.7.0`; macOS on 2026-12-05. The values below are the ones in
`src/select/look.rs` (the closed select) and `src/menu/look.rs` (the list): change them
together. The closed select is drawn as the
standard button of [button.md](button.md), with the differences listed here.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, pages "Pop-up and Pull-down Buttons" and "Menus", "Content Area", regular
  size. Checked on 2026-12-05.
- [Apple HIG: Pop-up buttons](https://developer.apple.com/design/human-interface-guidelines/pop-up-buttons):
  use. It gives no sizes or colors.

| Part | Value |
|---|---|
| Closed | the button of [button.md](button.md); padding 12 and 6, an up-and-down chevron |
| List | over the button, the chosen option on it; radius 12, padding 5, no border |
| List's shadows | black 30% 0 4 24, and a line of black 20% (dark 80%) around it |
| List colors | `#f6f6f6` with `#363636` text; dark `#2c2c2e` with white 96% |
| Option | 24 px, radius 8, 13 px medium, a check before the chosen one |
| Highlighted | accent, the theme's text color on it |
| Light inside the list | white 5% 0 ±4 blur 8 spread -4; white 15% 0 ±0.5; a line of 1 px, white 6%, dark 16% |

The system's menu is Liquid Glass. The kit fills it with `#e6e6e6` at 55% (dark `#5a5a5a`
at 50%) over a blur of 20, with distortion 0.3 and depth 0.9. GPUI can't blur what lies
under an element, and without a blur such a fill would show the window's text sharp
under that of the list. So the background is opaque, an estimate, and of the glass the
list has only the light inside: the kit's plus-lighter grays, taken as white of that
share.

Not as in the system:

- The list's glass lets nothing through.
- The closed button's chevron is the application's icon of 12 px, not Apple's symbol.

## Windows 11

Sources:

- [Microsoft Learn: Combo box](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/combo-box):
  pictures and use.
- [`ComboBox_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/ComboBox/ComboBox_themeresources.xaml):
  sizes and which color each part takes.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.
- [`CornerRadius_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/CornerRadius_themeresources.xaml):
  `OverlayCornerRadius` 8.

| Part | Value |
|---|---|
| Closed | at least 64 px wide, padding 11 at both ends, a down chevron of 12 px in secondary text (light `#9E000000`, dark `#C5FFFFFF`) |
| List | over the control, the chosen option on it; radius 8, content margin 4 above and below |
| List colors | light `#F9F9F9`, border `#0F000000`; dark `#2C2C2C`, border `#33000000` |
| Option | padding 11,5,11,7 (31 px), margin 5,2, radius 3, 14 px text |
| Chosen | subtle fill secondary (`#09000000`, `#0FFFFFFF`) and a pill of 3 by 16 px, radius 1.5, in the accent button's shade |
| Highlighted | the secondary fill; the chosen one takes the tertiary (`#06000000`, `#0AFFFFFF`) |

Not as in the source:

- The list is acrylic in WinUI. Here it is a solid color in its place.
- The shadow of the list is an estimate.
- The arrow is GPUI Kit's chevron, not the glyph of Segoe Fluent Icons.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Drop-down lists](https://developer.gnome.org/hig/patterns/controls/drop-downs.html):
  use.
- [GtkDropDown](https://docs.gtk.org/gtk4/class.DropDown.html): the widget.
- [`_dropdowns.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_dropdowns.scss):
  the closed face (6 px between label and arrow, a 16 px arrow).
- [`_popovers.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_popovers.scss)
  and [`_menus.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_menus.scss):
  the list and its shadow.
- [`_common.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_common.scss):
  menu margin 6, padding 12, radius 9; popover radius 15.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  popover colors.

| Part | Value |
|---|---|
| Closed | padding 10, 6 px to a down arrow of 16 px, otherwise a standard button |
| List | below the control by 6 px, at least 120 px wide, radius 15, padding 6 |
| List colors | `#ffffff` with `rgb(0 0 6 / 80%)` text; dark `#36363a` with white |
| Shadow | `0 0 0 1px` black 5%, `0 1px 5px 1px` black 9%, `0 2px 14px 3px` black 5% |
| Option | 32 px, padding 12, radius 9, a check after the chosen one |
| Highlighted | text color at 10% |

## With a search

`Select::searchable(true)` puts a field on top of the list that narrows it to the options
with the typed text in them, in any case. GNOME has this in `GtkDropDown` with
`enable-search`
([`gtkdropdown.ui`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/ui/gtkdropdown.ui),
GTK 4.20.0, checked on 2026-12-07); neither macOS nor Windows has such a list, so there
it is the list of a select with the skin's field in it.

| Part | macOS | Windows 11 | GNOME |
|---|---|---|---|
| Below the select by | 4 px | 4 px | 6 px |
| Between the field and the options | 5 px | 4 px | 6 px |
| Options' height at most | 240 px | 492 px | 400 px |
| At least as wide as | 200 px | 200 px | 200 px |

GNOME's gaps and height are the source's, and Windows' height is `ComboBox`'s
`MaxDropDownHeight` less the list's margins. The rest are estimates.

- The list opens below the select in every skin: with the field on top, the chosen option
  can't lie on the select.
- The field has a magnifier, the text "Search" and no menu of a right press: GPUI Kit's
  field has none inside a popup. `set_select_labels` translates the words.
- It highlights the chosen option when it opens, and the first found as text is typed.
- Space types; Enter chooses.

## Everywhere

- Without a search the list does not scroll: keep it short.
- Up and Down move without going round; Enter and Space choose; Escape, Tab or a press
  outside closes without choosing.
- No system's animation of the list is imitated.
- Home, End and, without a search, typing to find an option do nothing in the list.
- A press on the closed select, dragged to an option and let go, as macOS allows, chooses
  nothing.
