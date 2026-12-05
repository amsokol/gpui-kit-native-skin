# Sidebar: how each system draws it

macOS calls it a sidebar or source list, Windows the pane of a `NavigationView`, GNOME a
navigation sidebar.

Checked on 2026-12-05, against libadwaita 1.10.0, GTK 4.20.0, WinUI
`winui3/release/2.7.0` and the Apple page as it was that day. The values below are the
ones in `src/sidebar/look.rs`: change them together.

## macOS

Sources:

- [Apple HIG: Sidebars](https://developer.apple.com/design/human-interface-guidelines/sidebars):
  use. It gives **no sizes or colors**.
- [Apple Design Resources](https://developer.apple.com/design/resources/): the macOS UI
  kits for Figma and Sketch show the sidebar.

**No value here comes from a source.** They are estimates of the look of macOS 11 to 15,
with the medium row size.

| Part | Estimate |
|---|---|
| Sidebar | `#ececec`, a line of black 10% after it; dark `#2a2a2c`, black 50%; 10 px above and below |
| Item | 28 px, margin 10, radius 6, padding 8, 13 px text in black or white 85% |
| Chosen | accent with the theme's text color on it; without the focus, black or white at 10% or 12% |
| Pointer | no change |
| Keyboard focus | no ring: the accent shows it |

Not as in the system:

- The sidebar is translucent in macOS. Here it is a solid color in its place.
- Sections, icons, nesting and the small and large sizes are not there.

## Windows 11

Sources:

- [Microsoft Learn: NavigationView](https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview):
  pictures and use.
- [`NavigationView_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/NavigationView/NavigationView_themeresources.xaml):
  sizes and which color each part takes.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.
- [`NavigationView.SelectionFollowsFocus`](https://learn.microsoft.com/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.navigationview.selectionfollowsfocus):
  disabled by default.

| Part | Value |
|---|---|
| Pane | no background of its own while it is open beside the content |
| Item | 36 px, margin 4,2, radius 4, 14 px text 12 px from the item's edge (an empty icon column of 8 and a margin of 4) |
| Text | primary (`#E4000000`, `#FFFFFF`); pressed secondary (`#9E000000`, `#C5FFFFFF`) |
| Pointer, pressed | the subtle fill secondary (`#09000000`, `#0FFFFFFF`), tertiary (`#06000000`, `#0AFFFFFF`) |
| Chosen | secondary fill; tertiary under the pointer; secondary pressed |
| Pill | 3 by 16 px, radius 2, in the accent button's shade |
| Keyboard focus | the ring of [button.md](button.md) |

Not as in the system:

- Up and Down choose at once. WinUI moves only the focus, and Enter or Space chooses.
- 4 px above the first item and below the last: the margin of 2 and 2 more, an estimate.
- No icons, headers, nesting, compact pane or animation of the pill.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Sidebars](https://developer.gnome.org/hig/patterns/nav/sidebars.html): use.
- [`AdwSidebar`](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/class.Sidebar.html):
  the widget.
- [`_sidebars.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_sidebars.scss):
  the pane, `.navigation-sidebar` and the rows of `AdwSidebar`.
- [`_common.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_common.scss):
  menu margin 6, radius 9.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the sidebar's colors and the shares of the fills.
- [`gtklistbox.c`](https://gitlab.gnome.org/GNOME/gtk/-/blob/4.20.0/gtk/gtklistbox.c):
  the arrows choose and stop at the ends.

| Part | Value |
|---|---|
| Sidebar | `#ebebed` with `rgb(0 0 6 / 80%)` text and a line of `rgb(0 0 6 / 7%)`; dark `#2e2e32`, white, `rgb(0 0 6 / 36%)`; 6 px above and below |
| Item | 36 px, margin 6, 2 px between two, radius 9, padding 14 |
| Pointer, pressed | text color at 7% and 16% |
| Chosen | text color at 10%; 13% under the pointer, 19% pressed |

Not as in the source:

- The focus ring is that of a button, 2 px inside the row: an estimate.
- At an end, GTK moves the focus out of the list. Here it stays.
- The color of an unfocused window (backdrop) is not there.
- No sections, icons, search or context menus.

## Everywhere

- Up and Down stop at the first and the last item. Only GTK's source (above) says so;
  for macOS and Windows no source was found.
- Tab reaches the sidebar and the next Tab leaves it; the arrows move within it.
- Home, End, Page Up, Page Down and typing to find an item do nothing: `gpui::base::Tree`
  has none of them.
- A screen reader hears a tree and its items, as `gpui::base::Tree` says, not a list.
- A press with the right button does nothing.
