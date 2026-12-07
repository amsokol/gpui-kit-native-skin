//! What tabs look like in each skin. The values and where they come from are in
//! `reference/tabs.md`: change them together.

use gpui::{FontWeight, Hsla, transparent_black};

use crate::Skin;
use crate::look::{Paint, Palette, argb, black, look, white};
use crate::toggle_group::look::{Pill, SegmentedLook, States, segmented_look};

/// What lies behind the panel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct PanelFace {
    /// Where it begins, from the top of the control.
    pub(super) top: f32,
    pub(super) background: Hsla,
    /// A line of 1 px along its top.
    pub(super) line: Option<Hsla>,
    pub(super) radius: f32,
}

/// Everything needed to draw tabs and their panel.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct TabsLook {
    /// The tabs and the track around them, in the terms of a segmented group.
    pub(super) segments: SegmentedLook,
    /// From the track's edge to its tabs, left and right.
    pub(super) inset_x: f32,
    /// The same above and below.
    pub(super) inset_y: f32,
    /// Whether the row of tabs is in the middle, not at the left.
    pub(super) centered: bool,
    pub(super) face: Option<PanelFace>,
    /// Between the row of tabs and the panel.
    pub(super) gap: f32,
    pub(super) panel_padding: f32,
}

/// The look of tabs of `skin`.
pub(super) fn tabs_look(skin: Skin, palette: Palette) -> TabsLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

/// macOS's tab view: a segmented control in the middle of the top edge of a group box.
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> TabsLook {
    let mut segments = segmented_look(Skin::Mac, palette);
    // Opaque, so that the edge of the box does not show through it.
    segments.track = palette.background.blend(segments.track);
    let background = if palette.dark {
        white(0.03)
    } else {
        black(0.03)
    };
    TabsLook {
        face: Some(PanelFace {
            top: segments.height / 2.,
            background,
            line: None,
            radius: 12.,
        }),
        segments,
        inset_x: 0.,
        inset_y: 0.,
        centered: true,
        gap: 0.,
        panel_padding: 12.,
    }
}

/// The `NavigationView` of `WinUI` with its pane on top.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> TabsLook {
    let button = look(Skin::Windows, false, palette);
    // The accent in Windows' shade of it.
    let accent = look(Skin::Windows, true, palette).rest.background;
    let (hover, pressed, layer, line) = if palette.dark {
        (
            argb(0x0fff_ffff),
            argb(0x0aff_ffff),
            argb(0x4c3a_3a3a),
            argb(0x1900_0000),
        )
    } else {
        (
            argb(0x0900_0000),
            argb(0x0600_0000),
            argb(0x80ff_ffff),
            argb(0x0f00_0000),
        )
    };
    let clear = transparent_black();
    let paint = |background, foreground| Paint {
        background,
        foreground,
        border: clear,
    };
    let text = button.rest.foreground;
    let pressed_text = button.pressed.foreground;
    let rest = paint(clear, text);
    let disabled = paint(clear, button.disabled.foreground);
    let segments = SegmentedLook {
        track: clear,
        track_disabled: clear,
        track_border: None,
        radius: 0.,
        padding: 0.,
        // The margin of 4 px on each side of a tab.
        gap: 8.,
        equal: false,
        height: 44.,
        segment_radius: 4.,
        border: 0.,
        segment_padding: 12.,
        min_width: 36.,
        content_gap: 8.,
        text_size: 14.,
        text_weight: FontWeight::NORMAL,
        icon_size: 16.,
        off: States {
            rest,
            hover: paint(hover, text),
            pressed: paint(pressed, pressed_text),
            disabled,
        },
        on: States {
            rest,
            hover: rest,
            pressed: paint(clear, pressed_text),
            disabled,
        },
        disabled_opacity: 1.,
        edge: None,
        shadow: Vec::new(),
        plate: None,
        pill: Some(Pill {
            width: 16.,
            height: 3.,
            bottom: 4.,
            rest: accent,
            hover: accent,
            pressed: accent,
        }),
        separator: None,
        focus: button.focus,
    };
    TabsLook {
        face: Some(PanelFace {
            top: 48.,
            background: layer,
            line: Some(line),
            radius: 0.,
        }),
        segments,
        // 4 px around the row, and a tab's own margins of 4 and 2 px.
        inset_x: 8.,
        inset_y: 2.,
        centered: false,
        gap: 0.,
        panel_padding: 12.,
    }
}

/// `AdwInlineViewSwitcher`: a toggle group of labels, over a view without a frame.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> TabsLook {
    let mut segments = segmented_look(Skin::Adwaita, palette);
    // The style class `labels`: 8 px of the toggle and 6 px of its label.
    segments.segment_padding = 14.;
    segments.min_width = 24.;
    TabsLook {
        inset_x: segments.padding,
        inset_y: segments.padding,
        segments,
        centered: true,
        face: None,
        gap: 12.,
        panel_padding: 0.,
    }
}
