//! The parts of an open menu, which the lists of options (`list`) and the menus of
//! commands draw alike. What a part does is its owner's.

pub(crate) mod commands;
pub(crate) mod items;
mod keys;
pub(crate) mod list;
pub(crate) mod look;
pub(crate) mod place;
pub(crate) mod rows;

use gpui::prelude::*;
use gpui::{Div, ElementId, Pixels, Stateful, div, px};

use self::look::{MenuLook, RowPaint};

/// The panel that holds the rows.
pub(crate) fn panel(id: impl Into<ElementId>, menu: &MenuLook, min_width: Pixels) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_col()
        .gap(px(menu.row_spacing))
        .px(px(menu.padding_x))
        .py(px(menu.padding_y))
        .min_w(min_width.max(px(menu.min_width)))
        .rounded(px(menu.radius))
        .bg(menu.background)
        .when_some(menu.border, |this, color| {
            this.border_1().border_color(color)
        })
        .shadow(menu.shadows.clone())
        .text_size(px(menu.text_size))
        .font_weight(menu.text_weight)
        .line_height(gpui::relative(1.25))
        .whitespace_nowrap()
        .cursor_default()
}

/// A row of the panel in the colors of `paint`.
pub(crate) fn row(id: impl Into<ElementId>, menu: &MenuLook, paint: RowPaint) -> Stateful<Div> {
    div()
        .id(id)
        .relative()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(menu.mark_gap))
        .h(px(menu.row_height))
        .pl(px(menu.row_padding))
        .pr(px(menu.row_padding_end))
        .rounded(px(menu.row_radius))
        .bg(paint.background)
        .text_color(paint.foreground)
}

/// The line between two groups of rows.
pub(crate) fn separator(menu: &MenuLook) -> Div {
    div()
        .flex_none()
        .h(px(1.))
        .mx(px(menu.separator.margin_x))
        .my(px(menu.separator.margin_y))
        .bg(menu.separator.color)
}
