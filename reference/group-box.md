# GroupBox: how each system draws it

`GroupBox` is a group of settings under a title, and `GroupRow` a row of it: macOS'
grouped form, the settings cards of Windows 11 and GNOME's boxed list in a preferences
group.

Checked on 2026-12-08. The values are the ones in `src/group_box/look.rs`: change them
together.

## Sources

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, the pages "Group Boxes" and "Forms": the box, its rows and their text.
- The Windows Community Toolkit 8.3.261203, Microsoft's:
  [`SettingsCard.xaml`](https://github.com/CommunityToolkit/Windows/blob/8.3.261203/components/SettingsControls/src/SettingsCard/SettingsCard.xaml)
  (the card) and
  [`SettingsPageExample.xaml`](https://github.com/CommunityToolkit/Windows/blob/8.3.261203/components/SettingsControls/samples/SettingsPageExample.xaml)
  (the room between cards and the title of a group). `WinUI` 2.7.0 has no such control;
  its colors are in
  [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml).
- libadwaita:
  [`_lists.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_lists.scss)
  (boxed lists and rows),
  [`_preferences.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_preferences.scss),
  [`adw-preferences-group.ui`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-preferences-group.ui)
  and [`adw-action-row.ui`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-action-row.ui).

## What each skin draws

| Part | macOS | Windows 11 | GNOME |
|---|---|---|---|
| Box | one, filled black or white 3%, corners of 12 | none: each item a card of its own, 4 apart | one card, corners of 12, `.card`'s three shadows |
| Card | | `CardBackgroundFillColorDefault`, border of `CardStrokeColorDefault`, corners of 4 | `--card-bg-color` |
| Row | at least 40, 12 above and below, 10 at the sides | at least 68, 16 around | at least 54 (50 and the row's padding of 2), 14 at the sides |
| Line between items | 1, 5%, 10 short of the sides | none | 1, `--card-shade-color`, all the way |
| Title | 13, medium, 85% | 14 | GNOME's text size |
| Description | 11, 50% (dark 55%), 2 under the title | 12, `TextFillColorSecondary` | smaller, 55%, 3 under the title |
| Icon | 16 in 20, 10 before the title | 20, 2 before and 20 after it | 16, 12 before the title |
| Chevron | 12 (estimate) | 13, 14 before it | 16 |
| Title of the group | 13, bold, 10 in, 8 above the box (estimate) | 14, semibold, 1 in, 6 above the cards | bold, 12 above the card; 34 high and 6 above it without a description |
| Under the pointer, pressed | 5% and 10% (estimate) | `ControlFillColorSecondary` and `Tertiary` | 3% and 8% of the text's color |
| Disabled | text at 25% (estimate) | `TextFillColorDisabled`, `ControlFillColorDisabled` | half as strong |
| Keyboard focus | the button's ring, inside the row (estimate) | the button's ring, around the card | 2 px of the accent, half inside the row |

The kit's dark example form draws the titles of its rows at 55%; they are 85% here, as
the text of macOS is. The description of a Windows group and the room between controls
in a row are estimates.

## Behavior

- A row with `on_click` is one button: a click, Enter or Space opens it, and a screen
  reader hears its title and description. A press on a control in it is the control's
  alone.
- Other rows only show their text and controls. A row cannot name the control it is
  given, nor disable it: both are the application's.
- Anything that is not a row is in the group as a row is, with room around it.
- Right to left, the icon is on the right, the controls and the chevron on the left, and
  the chevron points left.

## Where it differs from the systems

- Windows' card moves its control under the text when narrow. Here the text wraps and
  the control stays beside it.
- `WinUI`'s border under the pointer is a gradient; here it is one color.
- GNOME's switch rows are switched by a press anywhere on them. Here only the switch is.
- There are no rows that open to more rows, such as `AdwExpanderRow`.
- macOS' group is flat: no Liquid Glass.
