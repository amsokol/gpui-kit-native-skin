# Changelog

What changes for those who use the library or run its gallery. The format is that of
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Nothing is released yet, so
everything is under "Unreleased".

## Unreleased

### Changed

- The library needs GPUI Kit 0.13.0, in place of 0.12.0: an application that uses it
  takes the same version. The gallery opens its window with the asynchronous
  `open_window` of that version.
- Gallery: its global allocator is Microsoft's mimalloc, from the release v3.7.2 of
  `microsoft/mimalloc` (`contrib/rust`).
- Gallery: the platform selector names the third skin "Adwaita", in place of "GNOME": it
  is a look, which other desktops may use.
- Gallery: on Linux the window has rounded corners, 15 px as GNOME's, in place of square
  ones.
- The Mac skin shows macOS 27, with the values of Apple's UI kit for it, in place of
  estimates of macOS 11 to 15. Controls are higher (a button 24 px, not 22 px), buttons,
  check boxes and radio buttons lose their borders and shadows, the thumbs of the switch
  and the slider are capsules, the spinner has 8 spokes, and the chosen item of a sidebar
  is gray, with a ring for the keyboard. The list of a `Select` has a new shape, the
  progress bar is 10 px high and fades toward its back while it moves, and the tooltip
  has square corners. `Breadcrumb` is as before: the kit has none.
- The Mac skin imitates Liquid Glass where macOS 27 has it: the thumbs of the switch and
  the slider are clear glass while pressed, and the list of a `Select` has its light.
- The tooltips of GNOME go below the pointer on a control higher than 48 px, and stay
  within 32 px of it along a wide one, as GTK places them.

### Fixed

- `Sidebar`: Down with no item current chose the second item, not the first.
- `Sidebar`: with no item current, the keyboard's focus did not show; the first item has
  the ring now.
- `Select`: Tab and Shift+Tab from the open list went to the first and the last control of
  the window, not to the select's neighbors.
- Windows' skin: the second border line of `Button` and `Select` goes while they are
  pressed. It stayed.
- Windows' skin: an empty radio button shows its dot while pressed. It showed none.

### Added

- `ListBox` and `ListRow`, a list in a frame to choose one row of: a table on macOS,
  `WinUI`'s `ListView` on Windows and GTK's framed list on GNOME.
- `GroupBox` and `GroupRow`, the groups of a settings window: macOS' grouped form, the
  settings cards of Windows 11 and GNOME's boxed list. A row can open something.
- `Popover`, a panel with your content beside the `Button` or `Toggle` that opens it:
  macOS', `WinUI`'s flyout and GTK's popover.
- `AppMenuBar`, the menu of `cx.set_menus` in a window: a menu bar in Windows' skin, a
  button in GNOME's, nothing in the Mac's.
- `MenuButton`, a button with a menu, and `ContextMenu`, the menu of a right click, with
  `PopupMenu` and `PopupMenuItem`: commands with icons, the keys bound to their actions,
  checks and groups of one, titles and submenus. The menu of GNOME's skin has an arrow
  toward what opened it, also in a text field.
- `Combobox`, a field to type any text in with a list of values for it: macOS's combo box,
  Windows' editable combo box, GNOME's entry linked to a button. The list narrows as text
  is typed, or with `ComboboxMatching::Highlight` stays whole and highlights a match.
- `Select::searchable`, a field on top of the list that finds the option. Such a list
  opens below the select and scrolls. `set_select_labels` translates its words and those
  of `Combobox`.
- `Dialog` and `AlertDialog`, modal windows: a sheet and a glass alert on the Mac,
  `ContentDialog` on Windows, `AdwDialog` and `AdwAlertDialog` on GNOME. They are written
  in the view and opened with `trigger`, `open` or a `DialogHandle`. An open dialog takes
  the focus and a closed one gives it back. `DialogAction` and `DialogClose` make buttons
  that confirm and cancel, and `set_dialog_labels` translates the built-in words.
- `Tabs` and `Tab`, a row of tabs over the panel of the selected one: segments on a group
  box on macOS, WinUI's top `NavigationView` on Windows 11 and GNOME's inline view
  switcher. The methods have the names of those of GPUI Kit's `TabBar`; `content` gives
  the panel. The row is one stop for Tab, and the arrow keys move along it.
- `Collapsible`, a section that opens under its header with motion: a disclosure triangle
  on macOS, WinUI's `Expander` on Windows 11 and GNOME's expander row. `open` and
  `content` are as in GPUI Kit's, which draws no header; here `title` gives it, and
  `on_change` the new value. The header answers to the keyboard.
- `Link`, drawn as the system's: accent text alone on macOS, WinUI's `HyperlinkButton` on
  Windows 11, and GNOME's underlined link button. As GPUI Kit's, it shows its children
  and opens `href`; unlike it, it can be followed with the keyboard, and a disabled one
  does nothing. `open_with` opens the target inside the application.
- `ToggleGroup`, toggles that belong together, with `single` for one of many. `segmented`
  draws them as the system's segmented control: macOS', the Windows Community Toolkit's
  `Segmented` and libadwaita's `AdwToggleGroup`. As GPUI Kit's, `on_click` gives the new
  value of every toggle.
- `Toggle`, a button that stays pressed, with `Button`'s shape: while on, tinted with the
  accent on macOS, filled with it on Windows 11, and darker on GNOME. As GPUI Kit's, it
  takes `checked` and gives `on_click` the new value.
- `NumberInput`, a field for a number: a stepper beside it on macOS, spin buttons in it on
  Windows 11 and GNOME, and none if asked. As GPUI Kit's, it takes an `InputState` with the
  step and range; the buttons and Up and Down step the value. Pass the range to the field
  with `min` and `max` too: Windows' and GNOME's buttons are disabled at the end of it.
  `set_number_input_labels` names the buttons for a screen reader.
- `Textarea`, a field for several lines: `Input`'s look, grown to the rows of the
  `TextareaState` that the application holds, with the same menu and a scrollbar drawn as
  the system's. The keyboard leaves it as in the system: Tab in the Windows skin,
  Ctrl+Tab in the others.
- `Input`, a field for one line of text, drawn as the text field of macOS, the text box of
  Windows 11 and the entry of GNOME. As GPUI Kit's, it takes an `InputState` that the
  application holds. A right click opens the menu of the system's fields, where Paste
  needs text on the clipboard and Select All text in the field; `set_input_menu_labels` sets its text.
- The features `macos`, `windows` and `adwaita`, one for each skin, all on by default.
  Without the system's own skin, controls take the first that is built of GNOME's,
  Windows' and the Mac's.
- `Breadcrumb` and `BreadcrumbItem`, drawn as the path control of macOS, the
  `BreadcrumbBar` of Windows 11 and the path bar of GNOME Files; mouse and keyboard.
- `Button`, drawn for macOS, Windows 11 and GNOME (Adwaita): standard and primary, with
  an icon, a tooltip and an accessible name, and the states hover, pressed, focus and
  disabled. The tooltip is drawn and placed as the system's: a help tag below the pointer
  on macOS, above the pointer on Windows, below the button on GNOME.
- `Select`, drawn as the pop-up button of macOS, the combo box of Windows 11 and the
  drop-down of GNOME, with the list of each; mouse and keyboard.
- `Sidebar`, drawn as the source list of macOS, the pane of Windows 11's `NavigationView`
  and GNOME's navigation sidebar; mouse and keyboard.
- `Switch`, drawn as the switch of macOS, the toggle switch of Windows 11 and the switch
  of GNOME, with a label and a tooltip; mouse and keyboard.
- `Checkbox`, drawn as the checkbox of macOS, the check box of Windows 11 and the check
  button of GNOME, with a label, a tooltip and an indeterminate state; mouse and keyboard.
- `Radio` and `RadioGroup`, drawn as the radio buttons of macOS, Windows 11 and GNOME, in a
  column or a row; mouse and keyboard.
- `Slider`, horizontal, drawn as the slider of macOS and Windows 11 and the scale of
  GNOME, with a range and a step; mouse and keyboard.
- `Progress`, a horizontal progress bar drawn as those of macOS, Windows 11 and GNOME, with
  an indeterminate state that moves.
- `Spinner`, drawn as the spinning progress indicator of macOS, the `ProgressRing` of
  Windows 11 and the spinner of GNOME, in a size and color of the skin or of its own.
- `Tooltip` and `TooltipExt::native_tooltip`, the tooltip of the controls for any element
  with an id. `Tooltip::build` takes the place of that of GPUI Kit's `Tooltip`.
- `Skin`, `skin` and `set_skin`: the system's skin by default, or one chosen for all
  controls.
- `set_adwaita_text_size`: the application gives the GNOME skin the size of the user's
  interface font.
- The gallery, an application in `gallery/` that shows the controls (`cargo run`), each
  on a page of its own, headed by its breadcrumb and chosen in a sidebar. Two
  selects in its title bar choose the platform and light or dark. It starts in the
  system's mode, and its accented controls take the system's accent color and follow it.
  On Linux it shows the desktop's interface font, with bold from a patched copy of
  `gpui-pre-wgpu` that is the gallery's own.
