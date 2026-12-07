# Dialog and AlertDialog: how each system draws them

Checked on 2026-12-07, against Apple's macOS 27 UI kit, WinUI `winui3/release/2.7.0`,
libadwaita 1.10.0 and the Apple, Microsoft and GNOME pages as they were that day. The
values below are the ones in `src/dialog/look.rs`: change them together.

This file holds links, not pictures: screenshots of the systems have no license that
lets this repository distribute them.

`Dialog` holds the application's own content and buttons. `AlertDialog` is a title, a
description and OK, with Cancel on request. "Accent" is the theme's `primary` color.

## Behavior

The same in every skin, from `gpui::base`:

- Escape cancels and Enter confirms, whichever button has the focus; Space presses that
  button. `keyboard(false)` turns Escape and Enter off together.
- Tab stays in the dialog. This needs `gpui::base::Root`, or GPUI Kit's, in the window.
- A screen reader gets a modal dialog or alert dialog, named by the title, with an
  alert's description.

Added here, which `gpui::base` leaves to its user: an opening dialog takes the focus,
and a closing one gives it back to what had it. The dialog itself has the focus, not a
button or a field of it. An application that stops drawing an open dialog without
closing it gets no focus back.

A click beside the dialog does not close it: none of the pages below names that as a way
to close one, and libadwaita's floating sheet has no handler for it.
`Dialog::overlay_closable(true)` turns it on; an alert has no such setting.

Not as in the systems:

- Windows and GNOME's applications press the button that has the focus on Enter; here
  Enter confirms, as on a Mac and in GPUI Kit. The owner kept it so (2026-12-07).
- GNOME's guidelines advise against Enter confirming what can't be undone. Here only
  `keyboard(false)` stops it, which stops Escape too.
- A dialog appears by fading in and goes at once. GPUI can't scale an element.
- While a dialog is open, a title bar that the application draws is covered with the
  rest of the window: it can't be dragged, nor its buttons pressed.
- A dialog over another dialog is not supported.

## Where it differs from GPUI Kit

- `new(id)`, not `new(cx)`, and the dialog is written in the view: there is no
  `window.open_dialog`.
- `trigger` takes this library's `Button`, which the keyboard presses too.
- `title` and `description` take text.
- `footer` adds one button per call, which the skin places.
- `DialogAction` and `DialogClose` get their button from `trigger`, not as a child.
- `overlay_closable` is off unless asked for.
- No `button_props`, `margin_top`, `centered`, `entrance` or `content`. A dialog is
  always in the middle of the window.

## macOS

Sources:

- [Apple HIG: Alerts](https://developer.apple.com/design/human-interface-guidelines/alerts):
  Cancel leads a row and is at the bottom of a stack; the default button trails or is on
  top; Escape cancels.
- [Apple HIG: Sheets](https://developer.apple.com/design/human-interface-guidelines/sheets).
- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, "Alerts" for `AlertDialog` and "Dialogs" for `Dialog`.

| Alert | Value |
|---|---|
| Width, radius | 260, 26 |
| Title, description | 13 px bold and regular, lines of 16, 10 apart, at the left |
| Space | 20 above the title, 22 beside the text, 16 around the buttons |
| Buttons | capsules of 28, in equal columns 8 apart; one above the other if too long |

| Dialog | Value |
|---|---|
| Width, radius | 390, 26 |
| Title, text | 14 px bold, 13 px |
| Space | 20 on every side |
| Buttons | push buttons of 24 at the right, 8 apart |

| Part | Light | Dark |
|---|---|---|
| Over the window | `#ABABAB` 60% | `#171717` 62% |
| Dialog | white | `#1E1E1E`, a 1 px border of white 20% |
| Dialog's shadows | 0 36 100 black 40%, 0 0 1 black 80% | 0 16 33 black 40%, the same |
| Alert | `#F6F6F6` | `#262626` |
| Alert's drop shadow | 0 18 46 black 25% | 0 18 48 black 45% |
| Text | black 85% | white |

The alert is Liquid Glass in the kit. GPUI can't blur what lies under an element, so it
has an opaque background, a line of light along its top and a thin rim: the background
colors and the rim are estimates.

Estimates: the 6 between a dialog's title and its text, the icon's place above the title
(the kit's pictures of an alert hide it), the close button, and the fade of 200 ms. The
buttons keep the colors of this library's push button, within 1% of the kit's alert.
Text is in the application's font, not SF Pro; corners are circles, not squircles.

## Windows 11

`ContentDialog`, which serves as both.

Sources:

- [Microsoft Learn: Dialog controls](https://learn.microsoft.com/en-us/windows/apps/design/controls/dialogs-and-flyouts/dialogs):
  the primary button is on the left and the close button on the right; Escape closes;
  Enter presses the default button unless the focused control takes it.
- [`ContentDialog_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/ContentDialog_themeresources.xaml):
  sizes, the layout and the fade.
- [`Common_themeresources_any.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/Common_themeresources_any.xaml):
  the colors and durations.

Geometry: 320 to 548 wide, at least 184 high, radius 8, a border of 1. The content has
24 around it, a 20 px semibold title 12 above 14 px text. The buttons are in a band of
their own with 24 around them, in equal columns 8 apart; a button alone takes the right
half.

| Part | Light | Dark |
|---|---|---|
| Over the window | `#4D000000` | `#4D000000` |
| Dialog and band of buttons | `#F3F3F3` | `#202020` |
| Behind the content | `#FFFFFF` | `#0DFFFFFF` |
| Line under it | `#0F000000` | `#19000000` |
| Border | `#66757575` | `#66757575` |
| Text | `#E4000000` | `#FFFFFF` |

It fades in over 83 ms, linearly.

Estimates: the shadow; the close button, which `ContentDialog` has not; the icon's place.

Not as in the source: it does not shrink from 105% as it appears. There is no third,
secondary button, but `footer` takes any number.

## GNOME (Adwaita)

`AdwAlertDialog` for `AlertDialog`, `AdwDialog` with a header bar for `Dialog`.

Sources:

- [GNOME HIG: Dialogs](https://developer.gnome.org/hig/patterns/feedback/dialogs.html):
  Cancel comes first; Escape cancels; Return confirms, but not what can't be undone.
- [libadwaita: AdwAlertDialog](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.AlertDialog.html)
  and [AdwDialog](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/1-latest/class.Dialog.html):
  pictures and use.
- [`adw-alert-dialog.c`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-alert-dialog.c):
  the widths and how the buttons are laid out.
- [`adw-floating-sheet.c`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/adw-floating-sheet.c):
  how it appears and closes.
- [`_message-dialog.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_message-dialog.scss),
  [`_dialogs.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_dialogs.scss),
  [`_labels.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_labels.scss),
  [`_header-bar.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_header-bar.scss)
  and [`_colors.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_colors.scss):
  sizes and colors.

| Alert | Value |
|---|---|
| Width, radius | 300 to 372, 18 |
| Title | 136% of the text, weight 800, centered, as the description is |
| Space | 32 above, 24 beside, 10 between title and description |
| Buttons | 44 high, radius 12, equal columns 12 apart; 12 above, 24 around |

| Dialog | Value |
|---|---|
| Radius | 15 |
| Header bar | 47 high, the title bold in its middle |
| Close button | a circle of 24 at the right; 10%, 15% and 30% of the text color |

| Part | Light | Dark |
|---|---|---|
| Over the window | `#000006` 14% | `#000006` 50% |
| Alert | `#FAFAFB` | `#36363A` |
| Dialog (the window's colors) | `#FAFAFB` | `#222226` |
| Text | `#000006` 80% | white |

Both have a 1 px line of white 7% inside the edge and three soft shadows.

The sheet's spring (stiffness 500, damping 0.62) first reaches its place after about
130 ms; the dialog fades in over that time, easing in and out.

Estimates, for `Dialog`: libadwaita leaves its size and content to the application, so
the width of 360 to 600, the space around the content and the row of buttons, laid out
as an alert's, are chosen here.

Not as in the source: the sheet does not grow from 80% as it appears; a narrow window
does not turn the dialog into a bottom sheet; a long title wraps rather than taking the
smaller `title-4`. The widths do not grow with the text size.
