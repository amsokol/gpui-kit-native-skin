# Input: how each system draws it

A field for one line of text. macOS calls it a text field, Windows a text box, GNOME an
entry.

All checked on 2026-12-05, against libadwaita 1.10.0 and WinUI `winui3/release/2.7.0`.
The values below are the ones in `src/input/look.rs`: change them together.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Text Fields", regular size; the placeholder's color from the page
  "Search Fields".
- [Apple HIG: Text fields](https://developer.apple.com/design/human-interface-guidelines/text-fields):
  use. It gives no sizes or colors.

| Part | Light | Dark |
|---|---|---|
| Size | 24 px high, radius 6, 6 px to the text | the same |
| Text | 13 px medium, black 85% | white |
| Placeholder | black 55% (`#737373`, plus-darker) | white 54% (`#8a8a8a`, plus-lighter) |
| Fill | `#ffffff` | `#1e1e1e` |
| Border, 1 px outside the field | black 5% | white 4% |
| Focus | 3.5 px outside and 1 px inside, accent 50% | the same |
| Caret | accent | accent |
| Selected text | on accent 30% | the same |
| Disabled | fill 50%, border black 4%, text black 25% | fill 50%, border white 4%, text white 25% |

The kit shows no selected text: its color is an estimate. The kit's plus-darker black and
plus-lighter grays are taken as black and white of that share.

The field has no Liquid Glass in macOS 27.

Not as in the system:

- The caret is 1 px wide, GPUI Kit's, not the kit's 2 px with round ends.
- The kit fades the whole disabled field of the dark theme once more, by half. Here its
  text stays at 25%, to be read.
- A disabled field's placeholder takes the color of its disabled text.
- The focus ring is of the theme's accent as it is.

## Windows 11

Sources:

- [Microsoft Learn: Text box](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/text-box):
  pictures and use.
- [`TextBox_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/TextBox_themeresources.xaml):
  which color each part takes, and the line along the bottom.
- [`Common_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources.xaml):
  the padding 10,5,6,6 and the border.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

| Part | Light | Dark |
|---|---|---|
| Size | 32 px high, radius 4, text 14 px, 11 px to it at the start and 7 at the end | the same |
| Text | `#E4000000` | `#FFFFFF` |
| Placeholder | `#9E000000` | `#C5FFFFFF` |
| Fill: rest, hover, focused | `#B3FFFFFF`, `#80F9F9F9`, `#FFFFFFFF` | `#0FFFFFFF`, `#15FFFFFF`, `#B31E1E1E` |
| Border, 1 px | `#0F000000` | `#12FFFFFF` |
| Line along the bottom | 1 px `#72000000` | 1 px `#8BFFFFFF` |
| Focused, along the bottom | 2 px accent | 2 px accent |
| Caret | the text's color | the text's color |
| Selected text | on accent 40% | the same |
| Disabled | fill `#4DF9F9F9`, text and placeholder `#5C000000`, no line along the bottom | fill `#0BFFFFFF`, `#5DFFFFFF` |

Not as in the source:

- Windows fills selected text with the accent and writes it in white. GPUI Kit's field
  keeps the text's color, so the fill is partly clear.
- The line along the bottom of a focused field is of the theme's accent as it is, not of
  the shade Windows takes for it.
- The line along the bottom lies in the corners' curve; WinUI's is a gradient over 2 px.
- No button to clear the text.

## GNOME (Adwaita)

Sources:

- [GNOME HIG: Text fields](https://developer.gnome.org/hig/patterns/controls/text-fields.html):
  use.
- [`_entries.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_entries.scss):
  size, padding, fill and placeholder.
- [`_drawing.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_drawing.scss):
  the focus ring.
- [`_common.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_common.scss):
  selected text.

| Part | Value |
|---|---|
| Size | 34 px high, radius 9, 9 px to the text, no border |
| Text | the window's text color, the size from `set_adwaita_text_size`, 11 pt without it |
| Placeholder | the text at 55% |
| Fill | the text color at 10% |
| Focus | 2 px ring inside the edge, accent 50% |
| Caret | the text's color |
| Selected text | on accent 30% |
| Disabled | all at 50% |

Not as in the source:

- libadwaita makes the accent darker or lighter for the focus ring. Here it is the
  theme's accent as it is.
- The ring appears at once; libadwaita draws it in over 200 ms.

## Everywhere

- GPUI Kit's `InputState` edits the text: the caret, selection, the keys of the system
  and input methods. The application holds it and takes the value and the events from it.
- Focus shows however it came, from the pointer too, as in all three systems.
- A press of the right button opens the menu of [menu.md](menu.md). The menu takes the
  focus, so the state reports `InputEvent::Blur` when it opens and `InputEvent::Focus`
  when it closes, as with the menu GPUI Kit draws on Linux. A numeric field is then
  clamped to its range, as on any blur.
- The menu is the library's: it sets the state's `on_context_menu` itself, in place of one
  the application set. `InputState::context_menu(false)` turns the menu off.
- No button to clear the text or to show a password, and no icon in the field.
- A disabled field is no stop for Tab.
