# ToggleGroup: how each system draws it

Checked on 2026-12-07, against Apple's macOS 27 UI kit, libadwaita 1.10.0, the Windows
Community Toolkit 8.3.261203 and WinUI `winui3/release/2.7.0`. The values below are the
ones in `src/toggle_group/look.rs`: change them together.

This file holds links, not pictures: screenshots of the systems have no license that
lets this repository distribute them.

Without `segmented` the toggles are buttons side by side ([toggle.md](toggle.md)), 8 px
apart on macOS and Windows and 6 px on GNOME. No source gives these gaps. The rest of
this file is about the segmented group. "Accent" is the theme's `primary` color.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, "Segmented Controls", "Content Area", regular size, active window.
- [Apple HIG: Segmented controls](https://developer.apple.com/design/human-interface-guidelines/segmented-controls):
  use. It gives no sizes or colors.

Geometry: 24 px, radius 6, segments without a gap, radius 6, 13 px medium, at least 30 px
wide. A line of 1 x 14 px lies between two segments that are off.

| Part | Light | Dark |
|---|---|---|
| Track | black 8% | white 8% |
| Line | `#E6E6E6` | `#262626` |
| Off: text | `#363636` | white |
| Off: pressed | black 16% | white 16% |
| Off: disabled text | `#B2B2B2` | white 25% |
| On | accent with black 3% | accent with white 4% |
| On: pressed | accent with black 15% | accent with white 14% |
| On: disabled | rest at 45%, text 50% | as light |

Not as in the system:

- The kit's segments hold icons. The 12 px beside a text, the 14 px icon and the 4 px
  between icon and text are estimates.
- The kit has no hover.
- The kit also has segmented controls "Over-glass", for those that lie on Liquid Glass,
  such as in a toolbar. This is the one of the content area, which has no glass.
- Text is in the application's font, not SF Pro; corners are circles, not squircles.

## Windows 11

WinUI has no segmented control. This is `Segmented` of the Windows Community Toolkit,
Microsoft's collection beside it (the owner's choice).

Sources:

- [Microsoft Learn: Segmented](https://learn.microsoft.com/en-us/dotnet/communitytoolkit/windows/segmented):
  what it is.
- [`Segmented.xaml`](https://github.com/CommunityToolkit/Windows/blob/8.3.261203/components/Segmented/src/Segmented/Segmented.xaml):
  the track and the space between segments.
- [`SegmentedItem.xaml`](https://github.com/CommunityToolkit/Windows/blob/8.3.261203/components/Segmented/src/SegmentedItem/SegmentedItem.xaml):
  sizes and which color each state takes.
- [`EqualPanel.cs`](https://github.com/CommunityToolkit/Windows/blob/8.3.261203/components/Segmented/src/EqualPanel.cs):
  segments of one width.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

Geometry: 32 px, radius 4, 1 px between segments, all as wide as the widest. A segment
has a 1 px border, 11 px beside its content, 14 px regular text, a 16 px icon and 8 px
between icon and text.

| Part | Light | Dark |
|---|---|---|
| Track, its border | `#06000000`, `#0F000000` | `#19000000`, `#12FFFFFF` |
| Off: text | `#E4000000` | `#FFFFFF` |
| Off: plate on hover, pressed | `#09000000`, `#06000000` | `#0FFFFFFF`, `#0AFFFFFF` |
| Off: pressed text | `#9E000000` | `#C5FFFFFF` |
| On | the standard button at rest ([button.md](button.md)) | the same |

- The plate under the pointer is 3 px inside the segment, 1 px from a neighbor.
- A segment that is on has an accent line of 16 x 3 px at its bottom, in the accent
  button's shade at rest, on hover and pressed.
- A disabled segment is at 55% opacity.

Not as in the source:

- The plate does not shrink to 96% while pressed, and the line does not grow: nothing is
  animated.
- The arrow keys don't move between segments, and choosing doesn't follow the focus: each
  segment is a stop for Tab, as `gpui::base`'s toggle is.

## GNOME (Adwaita)

Sources:

- [libadwaita: AdwToggleGroup](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.ToggleGroup.html):
  pictures and use.
- [`_toggle-group.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_toggle-group.scss):
  sizes, colors of the states, shadows.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the colors of the segment that is on.
- [`adw-toggle-group.c`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-toggle-group.c):
  which lines are hidden.

Geometry: 34 px, radius 9, 3 px around the segments, which are 28 px with radius 6, at
least 34 px wide, 8 px beside their content, bold. 3 px between segments, with a line of
1 x 22 px.

| Part | Value |
|---|---|
| Track | text color at 10%; disabled at 5% |
| Off: hover, pressed | text color at 7%, 16% |
| On, light | white, text `rgb(0 0 6 / 80%)` |
| On, dark | white 20%, text white |
| On: shadows | `0 1px 3px 1px` black 7%, `0 2px 6px 2px` black 3% |
| Line | text color at 15% |
| Disabled | label and icon at 30%; a segment that is on at 50%, without shadows |
| Focus | 2 px ring outside the segment, accent 50% |

Not as in the source:

- The lines beside a segment under the pointer stay. libadwaita hides them.
- GPUI draws a shadow under the whole segment, so in the dark one shows through it a
  little; CSS draws it around alone.
- The arrow keys don't move between segments: each is a stop for Tab.
- No animation.
