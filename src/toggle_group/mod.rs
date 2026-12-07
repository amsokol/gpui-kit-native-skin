//! Toggles that belong together: side by side as buttons, or as the segments of one
//! control. [`gpui::base::ToggleGroup`] names the group and [`gpui::base::Toggle`]
//! behaves; this module draws them and works out the new values.

pub(crate) mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::{Toggle as BaseToggle, ToggleGroup as BaseToggleGroup};
use gpui::component::{Icon, Sizable as _};
use gpui::prelude::*;
use gpui::{App, Axis, Div, Hsla, Stateful, StyleRefinement, Window, div, px};

use self::look::{Pill, SegmentedLook, Separator, States, button_gap, segmented_look};
use crate::button::ring_shown;
use crate::draw::{GROUP, focus_rings, overlay, palette};
use crate::look::{Paint, Side};
use crate::skin::text_size;
use crate::tooltip::{Tooltip, TooltipExt as _};
use crate::{Skin, Toggle};

type ClickHandler = Rc<dyn Fn(&Vec<bool>, &mut Window, &mut App)>;

/// The debug selectors by which tests find the group, its segments, followed by their
/// index, and the lines between them.
const GROUP_SELECTOR: &str = "native-skin-toggle-group";
const SEGMENT_SELECTOR: &str = "native-skin-segment";
const SEPARATOR_SELECTOR: &str = "native-skin-separator";

/// A group of [`Toggle`]s. The application holds their values: give each with
/// [`Toggle::checked`] and take all the new ones from [`ToggleGroup::on_click`]. The
/// builder methods have the names of those of GPUI Kit's group.
///
/// Each toggle is a stop for Tab. The group calls its own handler, not those of the
/// toggles.
///
/// [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: gpui::ElementId,
    items: Vec<Toggle>,
    single: bool,
    segmented: bool,
    disabled: bool,
    skin: Option<Skin>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl ToggleGroup {
    /// A group with this id and no toggles yet.
    pub fn new(id: impl Into<gpui::ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            single: false,
            segmented: false,
            disabled: false,
            skin: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a toggle.
    #[must_use]
    pub fn child(mut self, toggle: impl Into<Toggle>) -> Self {
        self.items.push(toggle.into());
        self
    }

    /// Adds toggles.
    #[must_use]
    pub fn children(mut self, toggles: impl IntoIterator<Item = impl Into<Toggle>>) -> Self {
        self.items.extend(toggles.into_iter().map(Into::into));
        self
    }

    /// Lets at most one toggle be on: turning one on turns the others off, and a click
    /// on the one that is on turns it off.
    #[must_use]
    pub fn single(mut self) -> Self {
        self.single = true;
        self
    }

    /// Draws the toggles as the segments of one control, as the system does, in place of
    /// buttons side by side. It changes the look alone.
    #[must_use]
    pub fn segmented(mut self) -> Self {
        self.segmented = true;
        self
    }

    /// Whether the whole group ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this group a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Calls `handler` with the new value of every toggle, in their order, after a
    /// click, or Enter or Space, on one of them.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&Vec<bool>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for ToggleGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The values after a click on the toggle at `clicked`.
fn next_values(values: &[bool], clicked: usize, single: bool) -> Vec<bool> {
    values
        .iter()
        .enumerate()
        .map(
            |(index, &on)| {
                if index == clicked { !on } else { on && !single }
            },
        )
        .collect()
}

impl RenderOnce for ToggleGroup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let values: Rc<[bool]> = self.items.iter().map(|item| item.checked).collect();
        let (single, disabled, handler) = (self.single, self.disabled, self.on_click);
        // Each toggle takes the group's skin, state and handler.
        let items = self.items.into_iter().enumerate().map(|(index, mut item)| {
            item.disabled |= disabled;
            item.on_click = handler.clone().map(|handler| {
                let values = values.clone();
                Rc::new(move |_: &bool, window: &mut Window, cx: &mut App| {
                    handler(&next_values(&values, index, single), window, cx);
                }) as _
            });
            item
        });

        let mut group = BaseToggleGroup::new(self.id)
            .axis(Axis::Horizontal)
            .debug_selector(|| GROUP_SELECTOR.to_owned())
            .flex()
            .flex_shrink_0()
            .items_center();
        if self.segmented {
            let mut look = segmented_look(skin, palette(cx));
            look.text_size = text_size(skin, look.text_size, cx);
            let look = Rc::new(look);
            let count = values.len();
            group = group
                .relative()
                .rounded(px(look.radius))
                .bg(if disabled {
                    look.track_disabled
                } else {
                    look.track
                })
                .p(px(look.padding))
                // Under the segments, which cover it where they have a border.
                .children(
                    look.track_border
                        .map(|color| overlay(look.radius, 0., 0.).border_1().border_color(color)),
                );
            if look.equal {
                let columns = u16::try_from(count).unwrap_or(u16::MAX);
                group = group.grid().grid_cols(columns).gap(px(look.gap));
            }
            for (index, mut item) in items.enumerate() {
                item.skin = item.skin.or(Some(skin));
                if let (false, Some(before)) = (look.equal, index.checked_sub(1)) {
                    let hidden = [before, index]
                        .iter()
                        .any(|&at| values.get(at).copied().unwrap_or(false));
                    group = group.child(separator(&look, look.separator, hidden, disabled));
                }
                group = group.child(Segment {
                    toggle: item,
                    look: look.clone(),
                    index,
                    last: index + 1 == count,
                });
            }
        } else {
            group = group
                .gap(px(button_gap(skin)))
                .children(items.map(|mut item| {
                    item.skin = item.skin.or(Some(skin));
                    item
                }));
        }
        group.style().refine(&self.style);
        group
    }
}

/// The space between two segments, with the line of the skin unless one of the two is on.
pub(crate) fn separator(
    look: &SegmentedLook,
    separator: Option<Separator>,
    hidden: bool,
    disabled: bool,
) -> Div {
    let line = separator.filter(|_| !hidden).map(|separator| {
        div()
            .debug_selector(|| SEPARATOR_SELECTOR.to_owned())
            .absolute()
            // In the middle of the space, or over the edge of two segments that meet.
            .left(px(((look.gap - 1.) / 2.).floor()))
            .top(px((look.height - separator.height) / 2.))
            .w(px(1.))
            .h(px(separator.height))
            .bg(if disabled {
                separator.disabled
            } else {
                separator.color
            })
    });
    div()
        .relative()
        .flex_shrink_0()
        .w(px(look.gap))
        .h(px(look.height))
        .children(line)
}

/// Gives `segment`, a toggle or a tab, the shape, colors and text of a segment in the
/// state `paint`.
pub(crate) fn face<E: InteractiveElement + Styled + FluentBuilder>(
    segment: E,
    look: &SegmentedLook,
    paint: Paint,
    icon_only: bool,
    disabled: bool,
) -> E {
    segment
        .group(GROUP)
        .relative()
        .flex_shrink_0()
        .cursor_default()
        .whitespace_nowrap()
        .h(px(look.height))
        .min_w(px(look.min_width))
        .when(!icon_only, |this| this.px(px(look.segment_padding)))
        .gap(px(look.content_gap))
        .rounded(px(look.segment_radius))
        .when(look.border > 0., |this| {
            this.border(px(look.border)).border_color(paint.border)
        })
        .bg(paint.background)
        .text_color(paint.foreground)
        .text_size(px(look.text_size))
        .font_weight(look.text_weight)
        .when(disabled, |this| this.opacity(look.disabled_opacity))
}

/// The colors of an enabled segment under the pointer and pressed. Where a plate shows
/// them, the segment changes its text color alone.
pub(crate) fn under_the_pointer<E: StatefulInteractiveElement>(
    segment: E,
    states: States,
    plated: bool,
) -> E {
    let style = move |style: StyleRefinement, paint: Paint| {
        let style = style.text_color(paint.foreground);
        if plated {
            style
        } else {
            style.bg(paint.background)
        }
    };
    segment
        .hover(|hovered| style(hovered, states.hover))
        .active(|pressed| style(pressed, states.pressed))
}

/// The plate inside a segment that is off, filled while the pointer is on the segment.
fn plate(look: &SegmentedLook, states: States, first: bool, last: bool) -> Option<Stateful<Div>> {
    look.plate.map(|plate| {
        let side = |at_the_end| {
            let inset = if at_the_end { plate.outer } else { plate.inner };
            px(inset - look.border)
        };
        div()
            .id("plate")
            .absolute()
            .top(px(plate.outer - look.border))
            .bottom(px(plate.outer - look.border))
            .left(side(first))
            .right(side(last))
            .rounded(px(look.segment_radius))
            .group_hover(GROUP, |style| style.bg(states.hover.background))
            .group_active(GROUP, |style| style.bg(states.pressed.background))
    })
}

/// The line at the bottom of a segment that is on.
pub(crate) fn pill_line(pill: Pill, disabled: bool) -> Div {
    let line = div()
        .id("pill")
        .w(px(pill.width))
        .h(px(pill.height))
        .rounded(px(pill.height / 2.))
        .bg(pill.rest);
    let line = if disabled {
        line
    } else {
        line.group_hover(GROUP, |style| style.bg(pill.hover))
            .group_active(GROUP, |style| style.bg(pill.pressed))
    };
    div()
        .absolute()
        .bottom(px(pill.bottom))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(line)
}

/// The second line of one side of a segment's border.
fn edge_line(look: &SegmentedLook, (side, color): (Side, Hsla)) -> Div {
    overlay(look.segment_radius, look.border, 0.)
        .map(|this| match side {
            Side::Top => this.border_t_1(),
            Side::Bottom => this.border_b_1(),
        })
        .border_color(color)
}

/// One toggle of a segmented group.
#[derive(IntoElement)]
struct Segment {
    toggle: Toggle,
    look: Rc<SegmentedLook>,
    index: usize,
    last: bool,
}

impl RenderOnce for Segment {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            toggle,
            look,
            index,
            last,
        } = self;
        let skin = toggle.skin.unwrap_or_else(|| crate::skin(cx));
        let on = toggle.checked;
        let disabled = toggle.disabled;
        let focus_handle = window
            .use_keyed_state(toggle.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ring = ring_shown(&focus_handle, disabled, window);
        let states = if on { look.on } else { look.off };
        let paint = if disabled {
            states.disabled
        } else {
            states.rest
        };
        let icon_only = toggle.icon.is_some() && toggle.label.is_none();
        let name = toggle.accessibility_label.or_else(|| toggle.label.clone());

        let mut segment = BaseToggle::new(toggle.id)
            .track_focus(&focus_handle)
            .pressed(on)
            .disabled(disabled);
        if let Some(name) = name {
            segment = segment.accessibility_label(name);
        }
        if let Some(handler) = toggle.on_click {
            segment =
                segment.on_change(move |checked, _, window, cx| handler(&checked, window, cx));
        }
        let mut segment = face(segment, &look, paint, icon_only, disabled)
            .debug_selector(move || format!("{SEGMENT_SELECTOR}-{index}"))
            .when(on && !disabled && !look.shadow.is_empty(), |this| {
                this.shadow(look.shadow.clone())
            });
        if !disabled {
            segment = under_the_pointer(segment, states, look.plate.is_some());
        }
        if let Some(text) = toggle.tooltip {
            segment = segment.native_tooltip(Tooltip::new(text).skin(skin));
        }
        segment.style().refine(&toggle.style);

        let plate = (!disabled && !on)
            .then(|| plate(&look, states, index == 0, last))
            .flatten();
        let pill = look
            .pill
            .filter(|_| on)
            .map(|pill| pill_line(pill, disabled));
        let edge = look.edge.filter(|_| on).map(|edge| edge_line(&look, edge));

        segment
            .children(plate)
            .children(
                toggle
                    .icon
                    .map(|icon| Icon::new(icon).with_size(px(look.icon_size))),
            )
            .children(toggle.label)
            .children(pill)
            .children(edge)
            .children(
                ring.then(|| focus_rings(look.segment_radius, look.border, look.focus))
                    .into_iter()
                    .flatten(),
            )
    }
}
