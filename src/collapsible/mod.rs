//! A section that opens under its header: the parts of [`gpui::base`] behave, the skin
//! draws them.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::{AccordionPanel, AccordionTrigger, Collapsible as BaseCollapsible, transition};
use gpui::prelude::*;
use gpui::{AnyElement, App, Div, ElementId, SharedString, StyleRefinement, Window, div, px, svg};

use crate::Skin;
use crate::button::ring_shown;
use crate::draw::{GROUP, focus_rings, palette, while_pressed};
use crate::skin::text_size;
use look::{CollapsibleLook, collapsible_look, motion};

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// A header that shows and hides what is under it, drawn as the system's: a disclosure
/// triangle on macOS, an expander on Windows 11 and an expander row on GNOME. The
/// application holds whether it is open: give it with [`Collapsible::open`] and take the
/// new value from [`Collapsible::on_change`].
///
/// `open` and `content` are as in GPUI Kit's collapsible, which draws no header. It is
/// as wide as what it is in; [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Collapsible {
    id: ElementId,
    title: Option<SharedString>,
    open: bool,
    disabled: bool,
    skin: Option<Skin>,
    on_change: Option<ChangeHandler>,
    content: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Collapsible {
    /// A closed section with this id, empty until it gets a title and content.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            open: false,
            disabled: false,
            skin: None,
            on_change: None,
            content: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Sets the text of the header.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Whether the content shows.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Adds to what shows while open.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content.push(content.into_any_element());
        self
    }

    /// Whether the header ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this section a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Calls `handler` with the new value on a click on the header, and on Enter or
    /// Space while it has focus.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Collapsible {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What the header says and answers to.
struct Trigger {
    id: ElementId,
    title: Option<SharedString>,
    open: bool,
    /// Whether the content takes room under the header, open or closing.
    shown: bool,
    disabled: bool,
    on_change: Option<ChangeHandler>,
}

/// The chevron, in its square where the skin has one.
fn sign(look: &CollapsibleLook, disabled: bool) -> AnyElement {
    let chevron = look.chevron;
    let color = if disabled {
        look.disabled_text
    } else {
        chevron.color
    };
    let sign = svg()
        .data(chevron.shape)
        .size(px(chevron.size))
        .flex_shrink_0()
        .text_color(color);
    match look.chevron_box {
        Some(square) => {
            let area = div()
                .id("chevron")
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .size(px(square.side))
                .rounded(px(square.radius))
                .child(sign);
            if disabled {
                area.into_any_element()
            } else {
                while_pressed(area, |over| over.bg(square.pressed))
                    .group_hover(GROUP, |over| over.bg(square.hover))
                    .into_any_element()
            }
        }
        None => sign.into_any_element(),
    }
}

fn header(
    trigger: Trigger,
    look: &CollapsibleLook,
    skin: Skin,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let Trigger {
        id,
        title,
        open,
        shown,
        disabled,
        on_change,
    } = trigger;
    let style = look.header;
    // The base trigger takes its focus from the application.
    let focus_handle = window
        .use_keyed_state((id.clone(), "focus"), cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        })
        .read(cx)
        .clone();
    let ring = ring_shown(&focus_handle, disabled, window);
    let foreground = if disabled {
        look.disabled_text
    } else {
        style.text
    };
    // A card's content continues its header.
    let joined = shown && look.content.radius > 0.;

    let chevron = look.chevron;
    let sign = sign(look, disabled);
    let label = title.clone().map(|title| {
        div()
            .when(style.full_width, |this| this.flex_1().min_w_0())
            .whitespace_nowrap()
            .text_ellipsis()
            .overflow_hidden()
            .child(title)
    });

    let mut element = AccordionTrigger::new(id)
        .open(open)
        .disabled(disabled)
        .debug_selector(|| "native-skin-collapsible-header".to_owned())
        .group(GROUP)
        .relative()
        .flex()
        .flex_shrink_0()
        .items_center()
        .cursor_default()
        .h(px(style.height))
        .pl(px(style.padding_left))
        .pr(px(style.padding_right))
        .gap(px(style.gap))
        .rounded(px(style.radius))
        .when(joined, |this| this.rounded_b(px(0.)))
        .when(style.border > 0., |this| {
            this.border(px(style.border))
                .border_color(style.border_color)
        })
        .bg(style.background)
        .text_color(foreground)
        .text_size(px(text_size(skin, style.text_size, cx)))
        .font_weight(style.text_weight);
    element = if disabled {
        element.opacity(look.disabled_opacity)
    } else {
        element
            .track_focus(&focus_handle)
            .hover(|over| over.bg(style.hover))
            .active(|over| over.bg(style.pressed))
    };
    if let Some(title) = title {
        element = element.aria_label(title);
    }
    if let Some(handler) = on_change {
        element = element.on_change(move |open, _, window, cx| handler(&open, window, cx));
    }
    let (before, after) = if chevron.leading {
        (Some(sign), None)
    } else {
        (None, Some(sign))
    };
    element
        .children(before)
        .children(label)
        .children(after)
        .children(
            ring.then(|| focus_rings(style.radius, style.border, look.focus))
                .into_iter()
                .flatten(),
        )
}

/// The box of the content.
fn panel(look: &CollapsibleLook) -> Div {
    let style = look.content;
    div()
        .debug_selector(|| "native-skin-collapsible-content".to_owned())
        .flex()
        .flex_col()
        .items_start()
        .pl(px(style.padding_left))
        .pr(px(style.padding_right))
        .pt(px(style.padding_top))
        .pb(px(style.padding_bottom))
        .min_h(px(style.min_height))
        .rounded_b(px(style.radius))
        .bg(style.background)
        .border_color(style.border_color)
        .border_l(px(style.border))
        .border_r(px(style.border))
        .border_b(px(style.border))
        .border_t(px(style.separator))
}

impl RenderOnce for Collapsible {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let open = self.open;
        let look = collapsible_look(skin, open, palette(cx));
        let progress = transition(
            ElementId::from((self.id.clone(), "motion")),
            if open { 1.0_f32 } else { 0. },
            motion(skin, open),
            window,
            cx,
        );
        // A closed section holds nothing: the keyboard must not reach what it hides.
        let shown = open || progress > 0.;

        let trigger = Trigger {
            id: self.id.clone(),
            title: self.title,
            open,
            shown,
            disabled: self.disabled,
            on_change: self.on_change,
        };
        let header = header(trigger, &look, skin, window, cx);
        // The header of a plain section is only as wide as it says.
        let header = if look.header.full_width {
            header.into_any_element()
        } else {
            div().flex().child(header).into_any_element()
        };

        let mut root = BaseCollapsible::new()
            .open(open)
            .flex()
            .flex_col()
            .w_full()
            .when_some(look.card.clone(), |this, card| {
                this.bg(card.background)
                    .rounded(px(card.radius))
                    .shadow(card.shadow)
            });
        root.style().refine(&self.style);
        root = root.child(header);
        if shown {
            let region = AccordionPanel::new()
                .open(true)
                .id((self.id.clone(), "panel"))
                .child(panel(&look).children(self.content));
            root = root.reveal((self.id, "reveal"), progress).content(region);
        }
        root
    }
}
