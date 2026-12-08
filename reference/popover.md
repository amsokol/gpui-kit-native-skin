# Popover: how each system draws it

`Popover` is a panel with the application's content beside the button that opens it:
macOS' `NSPopover`, `WinUI`'s `Flyout`, GNOME's `GtkPopover`.

Checked on 2026-12-07. The values are the ones in `src/popover/look.rs`: change them
together. The panel's background, text color, border and, on macOS and GNOME, the lines
of its shadow are those of a menu, in [select.md](select.md).

## Sources

- [Apple macOS 27 UI Kit](https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052) for
  Sketch, the "Popovers" symbols: radius, shadow and the outline of the arrow.
- [`FlyoutPresenter_themeresources.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/controls/dev/CommonStyles/FlyoutPresenter_themeresources.xaml)
  and [`generic.xaml`](https://github.com/microsoft/microsoft-ui-xaml/blob/winui3/release/2.7.0/src/dxaml/xcp/dxaml/themes/generic.xaml)
  (the sizes `FlyoutThemeMinWidth` and the like).
- [`_popovers.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/widgets/_popovers.scss)
  and [`_common.scss`](https://github.com/GNOME/libadwaita/blob/1.10.0/src/stylesheet/_common.scss)
  of libadwaita, and [`gtkpopover.c`](https://github.com/GNOME/gtk/blob/4.20.0/gtk/gtkpopover.c)
  of GTK (the arrow and the default side).

## What each skin draws

| Part | macOS | Windows 11 | GNOME |
|---|---|---|---|
| Side | below (estimate: the application picks it) | above (`WinUI`'s default `Placement`, not checked in these files) | below |
| Radius | 20, down to 8 on a low or narrow panel with an arrow (estimate) | 8 | 15 |
| Padding | 10 above and below, 14 at the sides (the owner's choice) | 16, and 15 above, 17 below | 8 |
| Width | as the content | 96 to 456 | as the content |
| Height | as the content | at least 40 | as the content |
| Shadow | black 25% (dark 45%), 18 down, blur 46 (48) | an estimate, a menu's | libadwaita's three |
| Arrow | 22 by 6.5: the kit's curve without its flat ends, smaller (the owner's choice) | none | 24 by 12 |
| Edge with the arrow | at least two corners of 8 and the arrow, 38 (estimate) | as the content | at least two radii and the arrow, 54 |
| From the trigger | the arrow's tip on it; 4 without one (estimate) | 4 (estimate) | the arrow's tip on it; on it without one |

The text is 13 px on macOS and 14 px on Windows, and GNOME's text size on GNOME.

## Behavior

- A press on the button opens and closes it, as do Enter and Space. Escape and a press
  outside close it, and the focus goes back where it was. A menu or a list opened from
  inside does not close it.
- While it is open a `Button` stays pressed, as a `MenuButton` does, and a `Toggle` is
  on. Neither macOS' nor `WinUI`'s button was checked for this.
- The arrow stands on the straight part of its side. On GNOME that side is never
  shorter than its two corners and the arrow, as in GTK's `get_minimal_size`. On macOS
  a low or narrow panel has smaller corners instead (an estimate: the kit draws one
  size only), and only a still shorter side is made longer. Smaller content is in the
  middle. The kit's own arrow is larger, 35.4 across without its flat ends.
- With no room on its side it takes the other one, and the arrow follows. On the first
  opening it is on its own side for one frame.
- It is not animated.

## Where it differs from the systems

- macOS' popover is Liquid Glass. Here it is opaque, with the light of the glass alone.
- The arrow is painted beside the panel: the lines along the panel's edge go on along
  it, the blurred shadows don't.
- A popover stays inside the window; the systems' may go past it.
- It does not scroll: content taller than the window is cut off.
- A screen reader hears a dialog with no name: `gpui::base` takes none.
