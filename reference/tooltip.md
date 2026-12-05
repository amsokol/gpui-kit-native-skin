# Tooltip: how each system draws it

macOS calls it a help tag, Windows and GNOME a tooltip. Here it is the text of the
`tooltip` method of a control, of `TooltipExt::native_tooltip` and of `Tooltip::build`.

Checked on 2026-12-05, against libadwaita 1.10.0, GTK 4.20.0,
gsettings-desktop-schemas 49.0, WinUI `winui3/release/2.7.0` and Apple's macOS 27 UI
kit. The values below are the ones in `src/tooltip/look.rs`: change them together.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Tooltips". Checked on 2026-12-05.
- [Apple HIG: Offering help](https://developer.apple.com/design/human-interface-guidelines/offering-help):
  use.
- [`NSView.toolTip`](https://developer.apple.com/documentation/appkit/nsview/tooltip):
  the system's own.

| Part | Value |
|---|---|
| Face | `#e7e7e7`; dark `#262626` with a line of white 15%; square corners |
| Shadows | black 20% 0 2 8, and black 40% 0 0 2 |
| Text | 11 px medium, `#4c4c4c`, dark white 96% |
| Padding | 6 left and right, 3 above and below |
| Width, estimate | wraps past 300 px |
| Place, estimate | 20 px below the pointer, starting at it |

## Windows 11

Sources:

- [Microsoft Learn: Tooltips](https://learn.microsoft.com/en-us/windows/apps/design/controls/tooltips):
  centered above the pointer by default.
- [`ToolTip_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/ToolTip_themeresources.xaml):
  sizes and which color each part takes.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.
- [`AcrylicBrush_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/Materials/Acrylic/AcrylicBrush_themeresources.xaml):
  the background's fallback color.

| Part | Value |
|---|---|
| Face | the acrylic's fallback, `#F9F9F9` or `#2C2C2C`, with a border of `#0F000000` or `#33000000`; radius 4; no shadow |
| Text | 12 px, `#E4000000` or `#FFFFFF`; wraps past 320 px |
| Padding | 9,6,9,8 inside the border |
| Place | centered above the pointer |

Not as in the system:

- The background is acrylic, which lets what is under it through. Here it is the color
  Windows uses without that effect.
- The 12 px between the pointer and the tooltip are an estimate.

## GNOME (Adwaita)

Sources:

- [`_tooltip.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_tooltip.scss):
  the look.
- [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  the border's color.
- [`gtktooltip.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtktooltip.c): the delay
  and the place.
- [`gtktooltipwindow.ui`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/ui/gtktooltipwindow.ui):
  the text wraps, 50 characters at most.
- [`org.gnome.desktop.interface`](https://github.com/GNOME/gsettings-desktop-schemas/blob/49.0/schemas/org.gnome.desktop.interface.gschema.xml.in):
  the pointer is 24 px by default (`cursor-size`).

| Part | Value |
|---|---|
| Face | `rgb(0 0 6 / 80%)` with a border of `rgb(255 255 255 / 10%)`, the same in light and dark; radius 9; no shadow |
| Text | white, GNOME's text size (`set_adwaita_text_size`, else 11 pt) |
| Padding | 6 above and below, 10 left and right |
| Width | the text wraps past 50 characters |
| Delay | 500 ms; 60 ms for the next one while one was just shown |
| Place | below the control grown by 4 px, centered; above it without room |
| Along a wide control | the middle of the tooltip is at most 32 px from the pointer |
| On a high control | higher than 48 px: below a 24 px square that starts 4 px left of and above the pointer |

Not as in the system:

- The next tooltip waits 500 ms like the first.
- GTK reads the size of the pointer from the system. Here it is the default, 24 px.
- `Tooltip::build` is not told which element it is for, so its tooltip goes by the
  pointer, as on a high control.
- `native_tooltip` on an element that scrolls its own content takes the element's bounds
  shifted by the scroll, and the tooltip goes with them.
- GTK counts the 50 characters by the font's average width. Here a character is half of
  the text size, an estimate.

## Everywhere

- GPUI times the tooltip: it shows after the pointer rests for 500 ms, and goes with a
  press, a scroll or the pointer leaving. For macOS and Windows no source for their
  delay was found.
- A tooltip stays inside the window; the systems' may reach past it.
- `Tooltip::build` takes the theme's font; the tooltips of the controls and of
  `native_tooltip` take the font of the text around their element.
- It appears at once; Windows fades it in.
- The keyboard focus shows none; Windows shows it.
