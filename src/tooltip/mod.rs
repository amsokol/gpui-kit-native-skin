//! The text shown while the pointer rests on a control: GPUI times it and
//! [`gpui::base::Tooltip`] names it to a screen reader, this module draws and places it.

mod look;
#[cfg(test)]
mod tests;

use gpui::base::{Align, Placement, Positioner, Tooltip};
use gpui::prelude::*;
use gpui::{
    AnyView, App, Bounds, BoxShadow, Context, Pixels, Render, SharedString, Window, point, px, size,
};

use self::look::{MaxWidth, Place, tooltip_look};
use crate::Skin;
use crate::draw::palette;
use crate::skin::text_size;

/// How tests find the tooltip.
const TOOLTIP_SELECTOR: &str = "native-skin-tooltip";

/// What a tooltip takes from its control, as that was drawn.
#[derive(Clone, Default)]
pub(crate) struct Control {
    /// In the window.
    pub(crate) bounds: Bounds<Pixels>,
    /// The font family of the text around it.
    pub(crate) font: SharedString,
}

/// GTK takes the font's average width of a character; half of the text size is an
/// estimate of it.
const CHAR_WIDTH: f32 = 0.5;

struct TooltipView {
    skin: Skin,
    text: SharedString,
    control: Control,
    /// Where the pointer was when the tooltip appeared: it does not follow it.
    pointer: Bounds<Pixels>,
}

/// The tooltip of `control`, which has the look of `skin`, for
/// [`gpui::StatefulInteractiveElement::tooltip`], which calls this as it shows it.
pub(crate) fn tooltip(
    skin: Skin,
    text: SharedString,
    control: Control,
    window: &mut Window,
    cx: &mut App,
) -> AnyView {
    let pointer = Bounds::new(window.mouse_position(), size(px(0.), px(0.)));
    cx.new(|_| TooltipView {
        skin,
        text,
        control,
        pointer,
    })
    .into()
}

impl Render for TooltipView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut look = tooltip_look(self.skin, palette(cx));
        look.text_size = text_size(self.skin, look.text_size, cx);
        let (anchor, side, align, gap) = match look.place {
            Place::BelowPointer(gap) => (self.pointer, Placement::Bottom, Align::Start, gap),
            Place::AbovePointer(gap) => (self.pointer, Placement::Top, Align::Center, gap),
            Place::BelowControl(gap) => {
                (self.control.bounds, Placement::Bottom, Align::Center, gap)
            }
        };
        let max_width = match look.max_width {
            MaxWidth::Pixels(width) => width,
            // With the padding and the border around the text.
            MaxWidth::Chars(count) => {
                count * look.text_size * CHAR_WIDTH + 2. * (look.padding_x + 1.)
            }
        };
        let font = self.control.font.clone();
        // GPUI draws a tooltip by the pointer; the positioner moves it to the
        // system's place and keeps it in the window.
        Positioner::side(anchor)
            .placement(side)
            .align(align)
            .offset(px(gap))
            .child(
                Tooltip::new("tooltip")
                    // GPUI lays a tooltip out from the window's root, where the
                    // font around the control does not reach.
                    .font_family(font.clone())
                    .text_size(px(look.text_size))
                    .line_height(gpui::relative(1.25))
                    .text_color(look.foreground)
                    .bg(look.background)
                    .border_1()
                    .border_color(look.border)
                    .rounded(px(look.radius))
                    .px(px(look.padding_x))
                    .pt(px(look.padding_top))
                    .pb(px(look.padding_bottom))
                    .max_w(px(max_width))
                    .when_some(look.shadow, |this, color| {
                        this.shadow(vec![BoxShadow {
                            color,
                            offset: point(px(0.), px(1.)),
                            blur_radius: px(4.),
                            spread_radius: px(0.),
                            inset: false,
                        }])
                    })
                    .child(
                        gpui::div()
                            .debug_selector(|| TOOLTIP_SELECTOR.to_owned())
                            .child(
                                gpui::div()
                                    .debug_selector(move || format!("{TOOLTIP_SELECTOR}-in-{font}"))
                                    .child(self.text.clone()),
                            ),
                    ),
            )
    }
}
