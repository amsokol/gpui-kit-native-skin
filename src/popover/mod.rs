//! A panel with the application's content beside the button that opens it.
//! `gpui::base::Popover` behaves: it opens and closes, moves the focus and keeps the
//! popups opened from inside. This module draws it and picks the side with room.

mod look;
mod place;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::{ElementExt as _, LayoutDirection, Popover as BasePopover, PopoverState};
use gpui::component::window_paddings;
use gpui::prelude::*;
use gpui::{
    Anchor, AnyElement, App, Background, Bounds, Context, Edges, ElementId, Entity, Fill,
    FocusHandle, Pixels, Size, StyleRefinement, Window, canvas, div, px,
};

use self::look::{PopoverLook, popover_look};
use crate::draw::{Arrow, paint_arrow, palette};
use crate::skin::text_size;
use crate::{Button, Skin, Toggle};

/// How tests find the panel, and the trigger of a popover that can open.
const PANEL_SELECTOR: &str = "native-skin-popover";
const TRIGGER_SELECTOR: &str = "native-skin-popover-trigger";

/// How close to the window's edge a panel may come, as `gpui::base` keeps it.
const WINDOW_MARGIN: f32 = 4.;

type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
type Content =
    Box<dyn FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement>;

/// What opens a [`Popover`]: a [`Button`] or a [`Toggle`].
pub struct PopoverTrigger(Trigger);

enum Trigger {
    Button(Box<Button>),
    Toggle(Box<Toggle>),
}

impl From<Button> for PopoverTrigger {
    fn from(button: Button) -> Self {
        Self(Trigger::Button(Box::new(button)))
    }
}

impl From<Toggle> for PopoverTrigger {
    fn from(toggle: Toggle) -> Self {
        Self(Trigger::Toggle(Box::new(toggle)))
    }
}

impl PopoverTrigger {
    fn is_disabled(&self) -> bool {
        match &self.0 {
            Trigger::Button(button) => button.is_disabled(),
            Trigger::Toggle(toggle) => toggle.disabled,
        }
    }

    fn draw(self, skin: Option<Skin>, open: bool) -> AnyElement {
        match self.0 {
            Trigger::Button(button) => button.opening(skin, open).into_any_element(),
            Trigger::Toggle(toggle) => toggle.opening(skin, open).into_any_element(),
        }
    }
}

/// A panel with the application's content beside the button that opens it, drawn as the
/// system's popover. The builder methods have the names of those of GPUI Kit's popover.
///
/// It opens below its button in the skins of macOS and GNOME, above it in Windows', and
/// on the other side when there is no room. While it is open a [`Button`] stays pressed
/// and a [`Toggle`] is on, whatever its `checked` says. A disabled one opens nothing,
/// and one disabled while open closes it. Without a trigger nothing is drawn. Escape and
/// a press outside close it.
///
/// Follow it with [`Popover::on_open_change`], not with the trigger's `on_click`: by the
/// time the pointer is let go a [`Toggle`] is already on, so its click says `false` as
/// the popover opens.
///
/// [`Styled`] methods apply on top of the skin's look, to the panel.
///
/// ```
/// use gpui::{ParentElement as _, div};
/// use gpui_kit_native_skin::{Button, Popover};
///
/// Popover::new("details")
///     .trigger(Button::new("details-button").label("Details"))
///     .child(div().child("Edited today."));
/// ```
#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: Option<PopoverTrigger>,
    content: Option<Content>,
    children: Vec<AnyElement>,
    anchor: Option<Anchor>,
    arrow: bool,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<OpenChange>,
    overlay_closable: bool,
    focus: Option<FocusHandle>,
    skin: Option<Skin>,
    style: StyleRefinement,
}

impl Popover {
    /// A popover with this id, closed, with no trigger and no content yet.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            content: None,
            children: Vec::new(),
            anchor: None,
            arrow: true,
            open: None,
            default_open: false,
            on_open_change: None,
            overlay_closable: true,
            focus: None,
            skin: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the button or toggle that opens and closes the popover.
    #[must_use]
    pub fn trigger(mut self, trigger: impl Into<PopoverTrigger>) -> Self {
        self.trigger = Some(trigger.into());
        self
    }

    /// Sets what the open popover holds. `PopoverState::dismiss` closes it from inside.
    #[must_use]
    pub fn content<F, E>(mut self, content: F) -> Self
    where
        E: IntoElement,
        F: FnOnce(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> E + 'static,
    {
        self.content = Some(Box::new(move |state, window, cx| {
            content(state, window, cx).into_any_element()
        }));
        self
    }

    /// Sets where the panel goes: the corner or side of the panel put to the trigger, so
    /// that `TopLeft` is below it and `LeftCenter` to its right.
    #[must_use]
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = Some(anchor.into());
        self
    }

    /// Whether the panel has an arrow to its trigger, as it does by default where the
    /// system's popover has one. Windows' has none either way.
    #[must_use]
    pub fn arrow(mut self, arrow: bool) -> Self {
        self.arrow = arrow;
        self
    }

    /// Whether the popover is open, held by the application: take the changes the user
    /// makes from [`Popover::on_open_change`].
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Whether a popover that holds its own state starts open.
    #[must_use]
    pub fn default_open(mut self, open: bool) -> Self {
        self.default_open = open;
        self
    }

    /// Calls `handler` when the user opens or closes the popover.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Whether a press outside closes the popover, as it does by default.
    #[must_use]
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.overlay_closable = closable;
        self
    }

    /// Gives the focus to `handle`, of something in the content, as the popover opens.
    #[must_use]
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
        self
    }

    /// Gives the popover, and a trigger with none of its own, a skin in place of
    /// [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }
}

impl ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for Popover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What is kept between two frames.
#[derive(Default)]
struct Kept {
    trigger: Bounds<Pixels>,
    panel: Option<Size<Pixels>>,
    /// `gpui::base`'s own state, from the last time the panel was drawn.
    state: Option<Entity<PopoverState>>,
}

/// The color of the arrow: the panel's, also one the application gave it.
fn arrow_fill(style: &StyleRefinement, look: &PopoverLook) -> Background {
    style
        .background
        .as_ref()
        .and_then(Fill::color)
        .unwrap_or_else(|| look.background.into())
}

/// Leaves the arrow its straight part between the two corners of its edge: a low or
/// narrow panel has smaller corners, whichever side the arrow is on, and an edge too
/// short even so is made longer. `last` is the size the panel had in the last frame.
fn make_room(look: &mut PopoverLook, arrow: Arrow, anchor: Anchor, last: Option<Size<Pixels>>) {
    let upright = matches!(anchor, Anchor::LeftCenter | Anchor::RightCenter);
    let edge = 2. * look.least_radius + arrow.width;
    let shortest = if upright {
        &mut look.min_height
    } else {
        &mut look.min_width
    };
    *shortest = shortest.max(edge);
    let length = last.map_or(px(0.), |panel| panel.width.min(panel.height));
    look.radius = place::corner(length, arrow.width, look.radius, look.least_radius);
}

/// The arrow of the panel, painted toward the trigger from wherever the panel is.
fn arrow(kept: &Entity<Kept>, arrow: Arrow, fill: Background, radius: f32) -> impl IntoElement {
    let kept = kept.clone();
    canvas(
        |_, _, _| {},
        move |panel, (), window, cx| {
            let trigger = kept.read(cx).trigger;
            if let Some((edge, at)) = place::pointing(trigger, panel, arrow.width, radius) {
                paint_arrow(window, panel, edge, at, arrow, fill);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

/// The panel with `content`, which tells `kept` its size.
fn panel(
    look: &PopoverLook,
    kept: &Entity<Kept>,
    style: &StyleRefinement,
    content: Vec<AnyElement>,
) -> impl IntoElement {
    let [top, right, bottom, left] = look.padding.map(px);
    let mut panel = div()
        .debug_selector(|| PANEL_SELECTOR.to_owned())
        .flex()
        .flex_col()
        .justify_center()
        .pt(top)
        .pr(right)
        .pb(bottom)
        .pl(left)
        .min_w(px(look.min_width))
        .when_some(look.max_width, |this, width| this.max_w(px(width)))
        .min_h(px(look.min_height))
        .rounded(px(look.radius))
        .bg(look.background)
        .when_some(look.border, |this, color| {
            this.border_1().border_color(color)
        })
        .shadow(look.shadows.clone())
        .text_color(look.text)
        .text_size(px(look.text_size))
        .font_weight(look.text_weight)
        .line_height(gpui::relative(1.25))
        .cursor_default();
    panel.style().refine(style);
    let kept = kept.clone();
    panel
        .children(content)
        .on_prepaint(move |bounds, window, cx| {
            if kept.read(cx).panel != Some(bounds.size) {
                kept.update(cx, |kept, _| kept.panel = Some(bounds.size));
                window.request_animation_frame();
            }
        })
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(trigger) = self.trigger else {
            return gpui::Empty.into_any_element();
        };
        let skin = self.skin;
        let kept =
            window.use_keyed_state(ElementId::from((self.id.clone(), "kept")), cx, |_, _| {
                Kept::default()
            });
        // A press on `gpui::base`'s popover opens it whatever the trigger says, so a
        // disabled trigger is drawn alone.
        if trigger.is_disabled() {
            // One disabled while open gives the focus back. Not `dismiss`, which calls
            // the application's handler, and the application is drawing now.
            if let Some(state) = kept.read(cx).state.clone()
                && state.read(cx).is_open()
            {
                state.update(cx, |state, cx| state.sync_open(false, window, cx));
            }
            return div().child(trigger.draw(skin, false)).into_any_element();
        }
        let drawn = skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = popover_look(drawn, palette(cx));
        look.text_size = text_size(drawn, look.text_size, cx);
        let arrowed = look.arrow.filter(|_| self.arrow);
        let gap = px(arrowed.map_or(look.gap, |arrow| arrow.height));

        let wanted = self.anchor.unwrap_or(look.anchor);
        let anchor = {
            let last = kept.read(cx);
            last.panel.map_or(wanted, |panel| {
                let frame = window_paddings(window);
                let margin = px(WINDOW_MARGIN);
                let free = Edges {
                    top: frame.top + margin,
                    right: frame.right + margin,
                    bottom: frame.bottom + margin,
                    left: frame.left + margin,
                };
                place::fitting(
                    wanted,
                    LayoutDirection::global(cx) == LayoutDirection::Rtl,
                    last.trigger,
                    panel,
                    gap,
                    window.viewport_size(),
                    free,
                )
            })
        };

        if let Some(arrow) = arrowed {
            make_room(&mut look, arrow, anchor, kept.read(cx).panel);
        }

        let (content, children, style) = (self.content, self.children, self.style);
        let fill = arrow_fill(&style, &look);
        let (measured, held) = (kept.clone(), kept);
        let mut popover = BasePopover::new(self.id)
            .anchor(anchor)
            .offset(gap)
            .default_open(self.default_open)
            .overlay_closable(self.overlay_closable)
            .trigger_with(move |open, _, _| {
                div()
                    .debug_selector(|| TRIGGER_SELECTOR.to_owned())
                    .child(trigger.draw(skin, open))
                    .on_prepaint(move |bounds, window, cx| {
                        if measured.read(cx).trigger != bounds {
                            measured.update(cx, |kept, _| kept.trigger = bounds);
                            // A closed popover only notes where it will open from.
                            if open {
                                window.request_animation_frame();
                            }
                        }
                    })
                    .into_any_element()
            })
            .content(move |state, window, cx| {
                let own = cx.entity();
                held.update(cx, |kept, _| kept.state = Some(own));
                let inside = content
                    .map(|content| content(state, window, cx))
                    .into_iter()
                    .chain(children)
                    .collect();
                div()
                    .relative()
                    .child(panel(&look, &held, &style, inside))
                    .children(arrowed.map(|shape| arrow(&held, shape, fill, look.radius)))
            });
        if let Some(open) = self.open {
            popover = popover.open(open);
        }
        if let Some(handle) = &self.focus {
            popover = popover.track_focus(handle);
        }
        if let Some(handler) = self.on_open_change {
            popover = popover.on_open_change(move |open, window, cx| handler(open, window, cx));
        }
        popover.into_any_element()
    }
}
