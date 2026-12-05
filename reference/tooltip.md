# Tooltip: how each system draws it

macOS calls it a help tag, Windows and GNOME a tooltip. Here it is the text of
`Button::tooltip`.

Checked on 2026-12-05, against libadwaita 1.10.0, GTK 4.20.0, WinUI
`winui3/release/2.7.0` and the Apple pages as they were that day. The values below are
the ones in `src/tooltip/look.rs`: change them together.

## macOS

Sources:

- [Apple HIG: Offering help](https://developer.apple.com/design/human-interface-guidelines/offering-help):
  use.
- [`NSView.toolTip`](https://developer.apple.com/documentation/appkit/nsview/tooltip):
  the system's own.

**No value here comes from a source.** They are estimates of the look of macOS 11 to 15.

| Part | Estimate |
|---|---|
| Face | `#f6f6f6` with a line of black 10%; dark `#2b2b2b`, white 10%; radius 5, a soft shadow |
| Text | 11 px, black or white 85% |
| Padding | 7 left and right, 3 above and below |
| Width | wraps past 300 px |
| Place | 20 px below the pointer, starting at it |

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

| Part | Value |
|---|---|
| Face | `rgb(0 0 6 / 80%)` with a border of `rgb(255 255 255 / 10%)`, the same in light and dark; radius 9; no shadow |
| Text | white, GNOME's text size (`set_adwaita_text_size`, else 11 pt) |
| Padding | 6 above and below, 10 left and right |
| Width | the text wraps past 50 characters |
| Delay | 500 ms; 60 ms for the next one while one was just shown |
| Place | below the control grown by 4 px, centered; above it without room |

Not as in the system:

- The next tooltip waits 500 ms like the first.
- GTK keeps the tooltip within 32 px of the pointer along a wide control, and places it
  by the pointer for a control higher than 56 px. Here it is centered on the control.
- GTK counts the 50 characters by the font's average width. Here a character is half of
  the text size, an estimate.

## Everywhere

- GPUI times the tooltip: it shows after the pointer rests for 500 ms, and goes with a
  press, a scroll or the pointer leaving. For macOS and Windows no source for their
  delay was found.
- A tooltip stays inside the window; the systems' may reach past it.
- It appears at once; Windows fades it in.
- The keyboard focus shows none; Windows shows it.
