# Changelog

What changes for those who use the library or run its gallery. The format is that of
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Nothing is released yet, so
everything is under "Unreleased".

## Unreleased

### Added

- `Button`, drawn for macOS, Windows 11 and GNOME (Adwaita): standard and primary, with
  an icon, a tooltip and an accessible name, and the states hover, pressed, focus and
  disabled.
- `Select`, drawn as the pop-up button of macOS, the combo box of Windows 11 and the
  drop-down of GNOME, with the list of each; mouse and keyboard.
- `Skin`, `skin` and `set_skin`: the system's skin by default, or one chosen for all
  controls.
- `set_adwaita_text_size`: the application gives the GNOME skin the size of the user's
  interface font.
- The gallery, an application in `gallery/` that shows the controls (`cargo run`). Two
  selects in its title bar choose the platform and light or dark. It starts in the
  system's mode, and its accented controls take the system's accent color and follow it.
  On Linux it shows the desktop's interface font, with bold from a patched copy of
  `gpui-pre-wgpu` that is the gallery's own.
