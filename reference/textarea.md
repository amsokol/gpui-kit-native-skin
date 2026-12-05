# Textarea: how each system draws it

A field for several lines of text. macOS calls it a text view, Windows a text box that
takes Return, GNOME a text view.

All checked on 2026-12-05, against libadwaita 1.10.0 and WinUI `winui3/release/2.7.0`.

It is the field of [input.md](input.md), taller: the same fill, border, radius, colors,
focus and text. The values are those of `src/input/look.rs`, and that page has their
sources. Why it is drawn so:

- Windows 11: its `TextBox` of several lines is the same box.
  [Microsoft Learn: Text box](https://learn.microsoft.com/en-us/windows/apps/develop/ui/controls/text-box).
- macOS: Apple's UI kit for macOS 27 has no text view. A field that wraps looks as one of
  one line does. [Apple HIG: Text views](https://developer.apple.com/design/human-interface-guidelines/text-views)
  gives no sizes or colors.
- GNOME: libadwaita has no entry of several lines, only a
  [`GtkTextView`](https://docs.gtk.org/gtk4/class.TextView.html) without a frame
  ([`_views.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_views.scss)),
  which an application puts in one of its own. This one is that of its entry.

The owner chose this on 2026-12-05.

## Size

A line is 1.3 of the text's size, in whole pixels. Above the first line and below the
last is what makes a field of one row as tall as an `Input`: 3.5 px in macOS, 7 in
Windows 11, and what the text's size leaves of 34 px in GNOME. The field is as tall as
the state's rows (`rows`, or `auto_grow` between two numbers), and as wide as its parent.
A height given with `Styled` makes it taller than its rows. One smaller than the rows is
not supported, as in GPUI Kit's field: the text goes past the frame. Give fewer rows.

Not as in the system: Windows 11 has 5 px above the text and 6 below; here it is 7 and 7.

## Leaving it with the keyboard

GPUI Kit's textarea keeps Tab and Shift+Tab to indent. Each skin gives its system's way
out (the owner, 2026-12-05):

| Skin | Next, previous | Tab |
|---|---|---|
| macOS | Ctrl+Tab, Ctrl+Shift+Tab | indents |
| Windows 11 | Tab, Shift+Tab | moves the focus, no indent |
| GNOME | Ctrl+Tab, Ctrl+Shift+Tab | indents |

Sources:

- [Apple: Mac keyboard shortcuts](https://support.apple.com/en-us/102650): Control-Tab
  goes to the next control from a text field. Of Control-Shift-Tab it says "the previous
  grouping of controls".
- [`TextBox`](https://learn.microsoft.com/en-us/windows/windows-app-sdk/api/winrt/microsoft.ui.xaml.controls.textbox)
  of WinUI has `AcceptsReturn` and no `AcceptsTab`, so Tab is left to move the focus.
  This is read from what the class lacks; no page found says it.
- [`gtktextview.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtktextview.c): the
  bindings of Ctrl+Tab and Ctrl+Shift+Tab.

A key binding of the application's for Ctrl+Tab comes before the field's. In the Windows
skin the keys of the state for indenting whole lines, Ctrl+] and Ctrl+[, still indent.

## Everywhere

- GPUI Kit's `TextareaState` edits, wraps the lines at the words and scrolls. The
  application holds it and takes the value and the events from it.
- The scrollbar of [scrollbar.md](scrollbar.md) lies over the field's edge while a longer
  text scrolls. With `soft_wrap(false)` lines don't wrap, and one lies along the bottom
  too. The bar can cover 2 or 3 px of the end of a full line, and the one along the
  bottom part of the last line.
- The padding is given to the editor with `set_editor_paddings`, as GPUI Kit's `Input`
  does it; GPUI Kit keeps that method out of its documentation.
- Enter starts a new line.
- A press of the right button opens the menu of [menu.md](menu.md), on the padding too.
  What [input.md](input.md) says of the menu holds here.
- No handle to make it larger with the pointer, and no suggestions of a spell checker.
- A disabled field takes no press and is no stop for Tab; the wheel still scrolls it.
