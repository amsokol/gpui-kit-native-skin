//! What a scrollbar looks like in each skin. The values and where they come from are in
//! `reference/scrollbar.md`: change them together.

use gpui::Hsla;

use crate::Skin;
use crate::look::Palette;
#[cfg(feature = "windows")]
use crate::look::argb;
#[cfg(feature = "adwaita")]
use crate::look::look;
#[cfg(feature = "macos")]
use crate::look::{black, white};

/// The thumb in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ThumbLook {
    pub(crate) color: Hsla,
    /// How thick it is.
    pub(crate) width: f32,
}

/// Everything needed to draw a scrollbar that lies over what it scrolls.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ScrollbarLook {
    /// The strip along the edge that answers the pointer.
    pub(crate) track_width: f32,
    /// From the edge to the thumb, in every state: GPUI Kit's scrollbar flickers when it
    /// moves under the pointer.
    pub(crate) inset: f32,
    pub(crate) radius: f32,
    /// The shortest the painted thumb gets.
    pub(crate) min_length: f32,
    pub(crate) rest: ThumbLook,
    /// With the pointer on the thumb.
    pub(crate) hover: ThumbLook,
    /// While the thumb is dragged.
    pub(crate) pressed: ThumbLook,
}

/// The look of a scrollbar of `skin`.
pub(crate) fn scrollbar_look(skin: Skin, palette: Palette) -> ScrollbarLook {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(palette),
        #[cfg(feature = "windows")]
        Skin::Windows => windows(palette),
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => adwaita(palette),
    }
}

/// The values of Apple's macOS 27 UI kit.
#[cfg(feature = "macos")]
fn mac(palette: Palette) -> ScrollbarLook {
    let thumb = ThumbLook {
        color: if palette.dark {
            white(0.55)
        } else {
            black(0.5)
        },
        width: 6.,
    };
    ScrollbarLook {
        track_width: 12.,
        inset: 3.,
        radius: 3.,
        // The kit gives none: an estimate.
        min_length: 24.,
        rest: thumb,
        hover: thumb,
        pressed: thumb,
    }
}

/// The values of `WinUI`'s `ScrollBar`.
#[cfg(feature = "windows")]
fn windows(palette: Palette) -> ScrollbarLook {
    let color = if palette.dark {
        argb(0x8bff_ffff)
    } else {
        argb(0x7200_0000)
    };
    let wide = ThumbLook { color, width: 6. };
    ScrollbarLook {
        track_width: 12.,
        inset: 3.,
        radius: 3.,
        min_length: 30.,
        rest: ThumbLook { color, width: 2. },
        hover: wide,
        pressed: wide,
    }
}

/// The values of libadwaita's overlay scrollbar.
#[cfg(feature = "adwaita")]
fn adwaita(palette: Palette) -> ScrollbarLook {
    let text = look(Skin::Adwaita, false, palette).rest.foreground;
    let thumb = |share: f32, width| ThumbLook {
        color: text.opacity(share),
        width,
    };
    ScrollbarLook {
        track_width: 12.,
        inset: 4.,
        // Round ends.
        radius: 99.,
        min_length: 40.,
        rest: thumb(0.2, 3.),
        hover: thumb(0.4, 8.),
        pressed: thumb(0.6, 8.),
    }
}

#[cfg(test)]
mod tests {
    use gpui::rgb;

    use super::scrollbar_look;
    use crate::Skin;
    use crate::look::Palette;

    const SKINS: [Skin; 3] = [Skin::Mac, Skin::Windows, Skin::Adwaita];

    fn palette(dark: bool) -> Palette {
        Palette {
            dark,
            accent: rgb(0x0035_84e4).into(),
            accent_foreground: gpui::white(),
            background: if dark { gpui::black() } else { gpui::white() },
        }
    }

    #[test]
    fn windows_and_gnome_widen_the_thumb_under_the_pointer() {
        let widths = SKINS.map(|skin| {
            let look = scrollbar_look(skin, palette(false));
            (look.rest.width, look.hover.width)
        });
        assert_eq!(widths, [(6., 6.), (2., 6.), (3., 8.)]);
    }

    #[test]
    fn the_thumb_stands_out_in_both_themes() {
        for skin in SKINS {
            let light = scrollbar_look(skin, palette(false)).rest.color;
            let dark = scrollbar_look(skin, palette(true)).rest.color;
            assert!(light.l < dark.l, "{skin:?}");
            assert!(light.a > 0. && dark.a > 0., "{skin:?}");
        }
    }

    #[test]
    fn the_thumb_stays_in_the_strip() {
        for skin in SKINS {
            let look = scrollbar_look(skin, palette(false));
            for thumb in [look.rest, look.hover, look.pressed] {
                assert!(look.inset + thumb.width <= look.track_width, "{skin:?}");
            }
        }
    }
}
