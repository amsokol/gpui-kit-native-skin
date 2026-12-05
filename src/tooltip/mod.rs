//! The text shown while the pointer rests on an element: GPUI times it and
//! [`gpui::base::Tooltip`] names it to a screen reader, this module draws and places it.

mod look;
#[cfg(test)]
mod tests;

use std::cell::OnceCell;
use std::rc::Rc;

use gpui::base::{Align, ElementExt as _, Placement, Positioner, Tooltip as BaseTooltip};
use gpui::component::ActiveTheme as _;
use gpui::prelude::*;
use gpui::{
    AnyView, App, Bounds, BoxShadow, Context, Pixels, Render, SharedString, Window, point, px, size,
};

use self::look::{MaxWidth, Place, gtk_anchor, tooltip_look};
use crate::Skin;
use crate::draw::palette;
use crate::skin::text_size;

/// How tests find the tooltip.
const TOOLTIP_SELECTOR: &str = "native-skin-tooltip";

/// GTK takes the font's average width of a character; half of the text size is an
/// estimate of it.
const CHAR_WIDTH: f32 = 0.5;

/// A tooltip that looks like the system's, for an element of the application's own.
/// The controls of this crate have a `tooltip` method of their own instead.
///
/// [`TooltipExt::native_tooltip`] places it as the system does by that element. Where
/// GPUI Kit's `Tooltip` stands, [`Tooltip::build`] takes its place:
///
/// ```
/// use gpui::prelude::*;
/// use gpui_kit_native_skin::{Tooltip, TooltipExt as _};
///
/// let placed_by_the_element = gpui::div().id("add").native_tooltip("Add");
/// let as_in_gpui_kit = gpui::div()
///     .id("remove")
///     .tooltip(|window, cx| Tooltip::new("Remove").build(window, cx));
/// ```
///
/// It holds text alone: GPUI Kit's `element`, `action`, `key_binding` and [`Styled`]
/// are not here.
#[derive(Debug, Clone)]
pub struct Tooltip {
    text: SharedString,
    skin: Option<Skin>,
}

impl Tooltip {
    /// A tooltip with this text.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            skin: None,
        }
    }

    /// Gives this tooltip a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// The view of the tooltip, for [`gpui::StatefulInteractiveElement::tooltip`], which
    /// calls this as it shows it.
    ///
    /// GPUI does not say there which element it is for, so GNOME's tooltip, which goes
    /// below its element, goes below the pointer. It is in the theme's font. For both as
    /// the system has them, use [`TooltipExt::native_tooltip`].
    pub fn build(self, window: &mut Window, cx: &mut App) -> AnyView {
        let control = Control::unknown(cx);
        self.show(control, window, cx)
    }

    fn show(self, control: Control, window: &mut Window, cx: &mut App) -> AnyView {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let pointer = Bounds::new(window.mouse_position(), size(px(0.), px(0.)));
        cx.new(|_| TooltipView {
            skin,
            text: self.text,
            control,
            pointer,
        })
        .into()
    }
}

impl From<&'static str> for Tooltip {
    fn from(text: &'static str) -> Self {
        Self::new(text)
    }
}

impl From<String> for Tooltip {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl From<SharedString> for Tooltip {
    fn from(text: SharedString) -> Self {
        Self::new(text)
    }
}

/// Gives an element with an id a [`Tooltip`] placed by it.
pub trait TooltipExt: StatefulInteractiveElement + ParentElement + Sized {
    /// Shows `tooltip` while the pointer rests on this element, in the element's font
    /// and where the system puts it.
    ///
    /// It takes the place of [`gpui::StatefulInteractiveElement::tooltip`]: an element
    /// has one or the other.
    ///
    /// To know where the element is, it adds an invisible child over it. On an element
    /// that scrolls its own content, that child scrolls too, and GNOME's tooltip goes
    /// where it went: give the tooltip to a child, or to an element around it.
    #[must_use]
    fn native_tooltip(self, tooltip: impl Into<Tooltip>) -> Self {
        let tooltip = tooltip.into();
        // The element as this frame draws it, for its tooltip.
        let control = Rc::new(OnceCell::new());
        let drawn = control.clone();
        self.on_prepaint(move |bounds, window, _| {
            drawn.get_or_init(|| Control {
                bounds: Some(bounds),
                font: window.text_style().font_family,
            });
        })
        .tooltip(move |window, cx| {
            let control = control
                .get()
                .cloned()
                .unwrap_or_else(|| Control::unknown(cx));
            tooltip.clone().show(control, window, cx)
        })
    }
}

impl<E: StatefulInteractiveElement + ParentElement> TooltipExt for E {}

/// What a tooltip takes from its element.
#[derive(Clone)]
struct Control {
    /// In the window, as it was drawn; `None` where that is not known.
    bounds: Option<Bounds<Pixels>>,
    /// The font family of the text around it.
    font: SharedString,
}

impl Control {
    /// An element nothing is known of: the theme's font.
    fn unknown(cx: &App) -> Self {
        Self {
            bounds: None,
            font: cx.theme().font_family.clone(),
        }
    }
}

struct TooltipView {
    skin: Skin,
    text: SharedString,
    control: Control,
    /// Where the pointer was when the tooltip appeared: it does not follow it.
    pointer: Bounds<Pixels>,
}

impl Render for TooltipView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut look = tooltip_look(self.skin, palette(cx));
        look.text_size = text_size(self.skin, look.text_size, cx);
        let (anchor, side, align, gap) = match look.place {
            Place::BelowPointer(gap) => (self.pointer, Placement::Bottom, Align::Start, gap),
            Place::AbovePointer(gap) => (self.pointer, Placement::Top, Align::Center, gap),
            Place::BelowControl => (
                gtk_anchor(self.control.bounds, self.pointer.origin),
                Placement::Bottom,
                Align::Center,
                0.,
            ),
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
                BaseTooltip::new("tooltip")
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
                    .font_weight(look.text_weight)
                    .shadow(
                        look.shadows
                            .into_iter()
                            .flatten()
                            .map(|shadow| BoxShadow {
                                color: shadow.color,
                                offset: point(px(0.), px(shadow.offset_y)),
                                blur_radius: px(shadow.blur),
                                spread_radius: px(0.),
                                inset: false,
                            })
                            .collect::<Vec<_>>(),
                    )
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
