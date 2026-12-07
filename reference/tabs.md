# Tabs: how each system draws them

Checked on 2026-12-07, against Apple's macOS 27 UI kit, WinUI `winui3/release/2.7.0` and
libadwaita 1.10.0. The values below are the ones in `src/tabs/look.rs`: change them
together.

This file holds links, not pictures: screenshots of the systems have no license that
lets this repository distribute them.

`Tabs` is a row of tabs and the panel of the selected one. Without content it is the row
alone. "Accent" is the theme's `primary` color.

The behavior is that of `gpui::base`, the same in every skin, after the ARIA tabs
pattern: the row is one stop for Tab; the arrow keys, Home and End move the focus
without selecting; Enter and Space select; disabled tabs are skipped.

Tabs that don't fit are neither scrolled nor put in a menu, in any skin. Nothing is
animated.

## macOS

Sources:

- [Apple HIG: Tab views](https://developer.apple.com/design/human-interface-guidelines/tab-views):
  the control lies on the top edge of the content area. It gives no sizes or colors.
- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, "Segmented Controls", "Content Area", and "Group Boxes".

The kit has no tab view. This one is put together from the two parts it has:

- the row is the segmented control of [toggle-group.md](toggle-group.md), 24 px, with
  the selected tab as a segment that is on;
- the panel's box is a group box: black 3% in light, white 3% in dark, radius 12, no
  border.

Estimates:

- the row is in the middle of the box's top edge, half of it above;
- the content is 12 px from the row and from the sides and bottom of the box;
- the track is its color of 8% over the window's background, opaque, so that the box's
  edge does not show through. On another background it keeps the window's color.

Text is in the application's font, not SF Pro; corners are circles, not squircles.

## Windows 11

`NavigationView` with its pane on top, WinUI's tabs for the views of one page.

Sources:

- [Microsoft Learn: NavigationView](https://learn.microsoft.com/en-us/windows/apps/design/controls/navigationview):
  use of the top pane.
- [`NavigationView_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/NavigationView/NavigationView_themeresources.xaml):
  sizes, margins, the indicator and which color each state takes.
- [`NavigationView.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/NavigationView/NavigationView.xaml):
  the row and the content area.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

Geometry: a row of 48 px at the left, 4 px from the edge. A tab is 44 px with margins of
4 px at the sides and 2 px above and below, radius 4, 12 px beside its content, 14 px
regular text, a 16 px icon and 8 px between icon and text.

| Part | Light | Dark |
|---|---|---|
| Text | `#E4000000` | `#FFFFFF` |
| Fill on hover, pressed, of a tab not selected | `#09000000`, `#06000000` | `#0FFFFFFF`, `#0AFFFFFF` |
| Pressed text | `#9E000000` | `#C5FFFFFF` |
| Disabled text | `#5C000000` | `#5DFFFFFF` |
| Panel | `#80FFFFFF` | `#4C3A3A3A` |
| Line along its top | `#0F000000` | `#19000000` |

The selected tab has no fill, but a line of 16 x 3 px in the accent, in Windows' shade
of it, 4 px from its bottom.

Not as in the source:

- The line does not slide from one tab to the next.
- The content is 12 px from the panel's edges, an estimate: `NavigationView` leaves that
  to the page.
- No back button, header, settings item or "More" menu.

## GNOME (Adwaita)

`AdwInlineViewSwitcher`, which is an `AdwToggleGroup` of the style class `labels`.

Sources:

- [libadwaita: AdwInlineViewSwitcher](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.InlineViewSwitcher.html):
  pictures and use.
- [`adw-inline-view-switcher.c`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-inline-view-switcher.c):
  what it is made of.
- [`_toggle-group.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_toggle-group.scss):
  sizes and colors.

The row looks as the group of [toggle-group.md](toggle-group.md), except that a tab has
14 px beside its text and may be as narrow as 24 px. The view has no frame.

Estimates: the row is in the middle, and the view 12 px under it. The application places
both in GNOME.

Not as in the source:

- The lines beside a tab under the pointer stay.
- GNOME's apps often put an `AdwViewSwitcher` in the header bar for the views of a whole
  window; this is the one for views inside it.
