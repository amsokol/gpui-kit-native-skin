//! The scrollbar of the skins: GPUI Kit's [`gpui::base::Scrollbar`] scrolls and fades,
//! this module gives it the system's shape and colors.

pub(crate) mod look;

use std::rc::Rc;

use gpui::base::input::{EditorScrollbarContext, EditorScrollbarRenderer};
use gpui::base::{Scrollbar, ScrollbarStyles};
use gpui::prelude::*;
use gpui::{ElementId, EntityId, px, transparent_black};

use self::look::{ScrollbarLook, ThumbLook};

/// The scrollbar that the editor `owner` draws.
pub(crate) fn renderer(owner: EntityId, look: ScrollbarLook) -> EditorScrollbarRenderer {
    Rc::new(move |context: EditorScrollbarContext, _, _| {
        Scrollbar::new(&context)
            .id(ElementId::from(("native-skin-scrollbar", owner)))
            .axis(context.axis())
            .placement(context.placement())
            .styles(|styles| styled(styles, look))
            .into_any_element()
    })
}

/// Every style of `look`, so that nothing of the theme's scrollbar shows through.
///
/// Base counts the gaps at the thumb's two ends in its shortest length.
pub(crate) fn styled(styles: ScrollbarStyles, look: ScrollbarLook) -> ScrollbarStyles {
    let thumb = move |thumb: gpui::base::ScrollbarThumbStyle, state: ThumbLook| {
        thumb
            .bg(state.color)
            .width(px(state.width))
            .inset(px(look.inset))
            .radius(px(look.radius))
            .min_length(px(look.min_length + 2. * look.inset))
    };
    let track = |track: gpui::base::ScrollbarTrackStyle| {
        track
            .bg(transparent_black())
            .border_color(transparent_black())
    };
    styles
        .track(|style| track(style).width(px(look.track_width)))
        .track_hover(track)
        .track_active(track)
        .thumb(|style| thumb(style, look.rest))
        .thumb_hover(|style| thumb(style, look.hover))
        .thumb_active(|style| thumb(style, look.pressed))
}
