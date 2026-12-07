# Link: how each system draws it

Checked on 2026-12-07, against Apple's macOS 27 UI kit, libadwaita 1.10.0, GTK 4.20.0 and
WinUI `winui3/release/2.7.0`. The values below are the ones in `src/link/look.rs`: change
them together.

This file holds links, not pictures: screenshots of the systems have no license that
lets this repository distribute them.

The link takes each system's shape: text alone on macOS, and on Windows and GNOME a
button without a face, with a button's size and padding (the owner, 2026-12-07). "Accent"
is the theme's `primary` color.

## macOS

Sources:

- [SwiftUI: Link](https://developer.apple.com/documentation/swiftui/link): what it is.
- [AppKit: `NSColor.linkColor`](https://developer.apple.com/documentation/appkit/nscolor/linkcolor):
  there is a color for links. It gives no value.

Apple's macOS 27 UI kit has no link, and neither page gives a size or a color, so every
value here is an estimate.

| What | Value |
|---|---|
| Height, padding | 16 px (a line of 13 px text), none |
| Text | 13 px regular, no underline |
| Rest, hover | accent (the owner's choice, 2026-12-07) |
| Pressed | accent under black 15% (light) or white 10% (dark), as a primary button |
| Disabled | accent 40% |
| Cursor | pointing hand |
| Focus ring | that of a push button ([button.md](button.md)), corners of 4 px |

A link has no Liquid Glass.

## Windows 11

Sources:

- [Microsoft Learn: Hyperlinks](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/hyperlinks)
  and [HyperlinkButton](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.hyperlinkbutton):
  use. `HyperlinkButton` is the link that stands alone.
- [`HyperlinkButton_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/HyperlinkButton_themeresources.xaml):
  which color each state takes, the padding, the corners and the focus margin.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the colors.
- [`HyperLinkButton_Partial.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/dxaml/xcp/dxaml/lib/HyperLinkButton_Partial.cpp):
  the hand cursor.

Geometry: 32 px high, side padding 12 (`ButtonPadding` 11 and a transparent border of 1),
corners of 4, 14 px regular, no underline. The focus ring is that of a button.

| State | Text, light | Text, dark | Fill, light | Fill, dark |
|---|---|---|---|---|
| Rest | accent Dark 2 | accent Light 3 | none | none |
| Hover | accent Dark 3 | accent Light 3 | black `#09` | white `#0F` |
| Pressed | accent Dark 1 | accent Light 2 | black `#06` | white `#0A` |
| Disabled | black `#5C` | white `#5D` | none | none |

Windows derives the shades from the system's accent; here they are estimates: Dark 1, 2
and 3 are the accent at 90%, 75% and 60% of its lightness, Light 2 and 3 the accent under
white 40% and 60%.

Not as in the source:

- The high contrast theme is not drawn.
- WinUI also has `Hyperlink`, a link inside a block of text. This is the control that
  stands alone, so beside text it keeps its padding.

## GNOME (Adwaita)

Sources:

- [GTK: GtkLinkButton](https://docs.gtk.org/gtk4/class.LinkButton.html): pictures and
  use. It is a button with the style class `.link`.
- [`gtklinkbutton.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtklinkbutton.c): the
  pointer cursor, and a label as its content, which makes it a `.text-button`.
- [`_links.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_links.scss):
  the colors and the underline.
- [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_buttons.scss):
  the padding, the focus ring and `:disabled`.
- [libadwaita: CSS Variables](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/css-variables.html):
  `--accent-color`, the accent as text, with its values for the system's accents.

Geometry: 34 px high, side padding 17, corners of 9, 11 pt (14.67 px) or the size given
with `set_adwaita_text_size`, regular weight, underlined, never filled. The focus ring is
2 px of the link's color at 50%, inside.

| State | Text |
|---|---|
| Rest, pressed | `--accent-color`: the accent with its `OKLab` lightness at most 0.5 (light) or at least 0.85 (dark) |
| Hover | that, its HSL saturation and lightness times 1.1 |
| Disabled | the window's text at 50%, the whole link at 50% opacity |

The conversion is by [Björn Ottosson's matrices](https://bottosson.github.io/posts/oklab/),
and a test holds it to the values libadwaita documents.

Not as in the source:

- A followed link gets no color of its own: `gpui::base` doesn't remember which links
  were followed.
- GTK shows the address in a tooltip of its own. Here the application sets `tooltip`.
