# Collapsible: how each system draws it

Checked on 2026-12-07, against Apple's macOS 27 UI kit, libadwaita 1.10.0, GTK 4.20.0 and
WinUI `winui3/release/2.7.0`. The values below are the ones in `src/collapsible/look.rs`:
change them together.

This file holds links, not pictures: screenshots of the systems have no license that
lets this repository distribute them.

Each system gets the form it is used to (the owner, 2026-12-07): a disclosure triangle on
macOS, an expander on Windows 11 and an expander row on GNOME. All three open and close
with motion (the owner, 2026-12-07); with "reduce motion" on, at once. The chevron
changes at once.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Forms": the row with a disclosure, closed and open.
- [Apple HIG: Disclosure controls](https://developer.apple.com/design/human-interface-guidelines/disclosure-controls):
  the triangle points inward from the leading edge when closed and down when open.
- [SwiftUI: DisclosureGroup](https://developer.apple.com/documentation/swiftui/disclosuregroup):
  what it is.

| What | Value | From |
|---|---|---|
| Title | 13 px medium, black 85% (light), white (dark) | kit |
| Chevron | right when closed, down when open, the title's color | kit, HIG |
| Title's start | 18 px from the leading edge | kit |
| Header | 20 px high, as wide as its content | estimate |
| Content | 18 px from the leading edge, 8 px under the header | estimate |
| Disabled | black or white 25% | that of the kit's disclosure button |
| Motion | 250 ms, ease in and out | estimate |
| Focus ring | that of a push button ([button.md](button.md)), corners of 4 px | |

Under the pointer and while pressed nothing changes. The triangle has no Liquid Glass;
the kit's round "Disclosure Button", which can lie over glass, is another control.

Not as in the system:

- The kit's row lies in a grouped form, with a subtitle. This is the disclosure alone.

## Windows 11

Sources:

- [Microsoft Learn: Expander](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/expander):
  pictures and use.
- [`Expander_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/Expander/Expander_themeresources.xaml):
  the sizes and which color each state takes.
- [`Expander.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/Expander/Expander.xaml):
  the corners while open and the motion.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the colors.

Header: 48 px high, 1 px border, corners of 4 (the top ones alone while open), 16 px to
the 14 px title, and at the end a 32 px square with a 12 px chevron, 8 px from the edge:
down when closed, up when open. Content: the same border without its top, 16 px of
padding, at least 48 px.

| What | Light | Dark |
|---|---|---|
| Header fill | white `#B3` | white `#0D` |
| Content fill | `#F6F6F6` `#80` | white `#08` |
| Border | black `#0F` | black `#19` |
| Text, chevron | black `#E4` | white |
| Text, chevron, disabled | black `#5C` | white `#5D` |
| Square, under the pointer | black `#09` | white `#0F` |
| Square, pressed | black `#06` | white `#0A` |

Motion: 333 ms to open with the spline 0, 0, 0, 1, and 167 ms to close with 1, 1, 0, 1.
The focus ring is that of a button.

Not as in the source:

- WinUI slides the content; here it is uncovered from the top.
- WinUI's chevron is an animated icon; here it changes at once.
- An expander that opens upward, and the high contrast theme, are not drawn.

## GNOME (Adwaita)

Sources:

- [libadwaita: AdwExpanderRow](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.ExpanderRow.html):
  pictures and use.
- [`adw-expander-row.ui`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-expander-row.ui):
  the header row, its arrow and the revealer.
- [`_lists.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_lists.scss):
  the row's height and padding, the arrow, the content's fill and the states.
- [`_misc.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_misc.scss):
  `.card`, its corners and shadow.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the colors of a card.
- [`gtkrevealer.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtkrevealer.c): the
  motion, 250 ms with ease-out cubic.

A card with corners of 12 and the shadow of `.card`. Header: 54 px (50, and the row's
padding of 2), 14 px at the sides, 11 pt (14.67 px) or the size given with
`set_adwaita_text_size`, and a 16 px arrow 9 px after the title.

| What | Light | Dark |
|---|---|---|
| Card | white | white 8% |
| Text | `rgb(0 0 6)` 80% | white |
| Arrow, closed (down) | the text at 55% | the same |
| Arrow, open (up) | `--accent-color` ([link.md](link.md)) | the same |
| Under the pointer, pressed | the text at 3%, 8% | the same |
| Line under the header | `rgb(0 0 6)` 7% | `rgb(0 0 6)` 36% |
| Content fill | that at half | the same |
| Disabled | the header at 50% opacity | the same |

The focus ring is 2 px of `--accent-color` at 50%, half inside the row.

Not as in the source:

- The content of `AdwExpanderRow` is a list of rows. Here it is the application's own,
  with 12 px above and below it and 14 px at the sides: an estimate.
- Several expander rows share one card in a list. Here each has its own.
- libadwaita turns the arrow over 200 ms; here it changes at once.
- The subtitle, prefixes, suffixes and the switch of the row are not there.
- `GtkExpander`, the plain triangle, is another control.

## Not in any skin

- The header holds text alone.
- The content's width doesn't widen the section: it takes the width of what it is in.
