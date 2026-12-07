# Combobox: how each system draws it

A field to type any text in, with a button that lists values for it. macOS calls it a
combo box, Windows an editable combo box, GNOME had `GtkComboBox` with an entry.

All checked on 2026-12-07, against libadwaita 1.10.0, GTK 4.20.0, WinUI
`winui3/release/2.7.0` and Apple's macOS 27 UI kit. The values below are the ones in
`src/combobox/look.rs`: change them together. The field itself is that of
[input.md](input.md), the list's panel and rows those of [select.md](select.md), its
scrollbar that of [scrollbar.md](scrollbar.md); only what differs is given here.

## macOS

Sources:

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, page "Combo Boxes", regular size.
- [Apple HIG: Combo boxes](https://developer.apple.com/design/human-interface-guidelines/combo-boxes):
  use. It gives no sizes or colors.

| Part | Light | Dark |
|---|---|---|
| Button | 24 by 20 px in the field's end, 2 px from its edge, radius 4.5 | the same |
| Fill: rest, pressed, disabled | black 8%, 16%, 4% | white 7%, 16%, 4% |
| Chevron | 10 px, black 85%, disabled 25% | white, disabled 25% |
| Pointer | no change | no change |
| List | 4 px below the field and as wide, no check, padding 11 in a row | the same |
| List's height | five rows, 120 px | the same |

Estimates: the kit shows no open list, so the gap to it and the five rows are. The
kit's button has no Liquid Glass; the list has the light of a menu's glass
([select.md](select.md)).

## Windows 11

Sources:

- [Microsoft Learn: Combo box](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/combo-box):
  pictures and use.
- [`ComboBox_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/ComboBox/ComboBox_themeresources.xaml):
  the editable mode, `ComboBoxEditableTextPadding` and `MaxDropDownHeight`.
- [`ComboBox_Partial.cpp`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/dxaml/xcp/dxaml/lib/ComboBox_Partial.cpp):
  the list of an editable box opens below it.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the color values.

| Part | Light | Dark |
|---|---|---|
| Button | 30 by 24 px, 4 px around it, radius 4 | the same |
| Fill: pointer, pressed | `#09000000`, `#06000000` | `#0FFFFFFF`, `#0AFFFFFF` |
| Chevron | 12 px, ending 14 px from the edge, `#9E000000`, disabled `#5C000000` | `#C5FFFFFF`, disabled `#5DFFFFFF` |
| List | below the field and as wide, with the pill by the option that the text is | the same |
| List's height | at most 504 px with its margins | the same |

Not as in the source:

- While the field has the focus, WinUI presses the button in another fill.
- The chevron is the skin's own shape, not the animated icon.

## GNOME (Adwaita)

GTK deprecated `GtkComboBox` in 4.10 and has no other box to type in with a list;
libadwaita still styles it.

Sources:

- [GtkComboBox](https://docs.gtk.org/gtk4/class.ComboBox.html): the widget.
- [`_deprecated.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_deprecated.scss):
  a combo box is styled as a drop-down.
- [`_linked.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_linked.scss):
  the entry and the button joined.
- [`_buttons.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_buttons.scss):
  a button's padding of 10 px.
- [`gtkdropdown.ui`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/ui/gtkdropdown.ui):
  a list at most 400 px high.

| Part | Value |
|---|---|
| Button | 36 px wide and as high as the field, round at the field's end, 9 px after the text |
| Line before it | 1 px, text color at 10% |
| Arrow | 16 px, in the text's color; disabled at half |
| Fill: pointer, pressed | text color at 5.5% and 22% over the field's 10%, to a button's 15% and 30% |
| List | 6 px below the field and as wide, no check |
| List's height | at most 400 px |

Not as in the source:

- The ring of focus goes around the field and the button together; GTK rings the entry
  alone.
- The height of the list is that of `GtkDropDown`.

## Everywhere

- The list opens on typing, on the button and on Up or Down, and closes on Escape, Tab, a
  choice, a press elsewhere or a right press in the field, which opens the field's menu.
- Opened by the button or a key, the list has every option, with the one that the text is
  or begins highlighted.
- `ComboboxMatching::Filter`, the default, then narrows the list as text is typed, which
  none of the three systems does; `ComboboxMatching::Highlight` highlights in the whole
  list, as macOS and Windows do. Case does not matter.
- Enter chooses the highlighted option. With none, or with the list closed, it goes on,
  as in a field: the application gets `InputEvent::PressEnter`, and a dialog around is
  confirmed.
- A choice is an edit: the state reports a change, and undo takes it back.
- The field completes no text as it is typed, as a Mac's combo box can.
- Options are matched as they were last drawn, so the control is not made for
  suggestions fetched as the user types.
- No system's animation of the list is imitated.
