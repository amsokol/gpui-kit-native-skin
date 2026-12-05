//! An on/off switch: [`gpui::base::Switch`] behaves, this module draws.

mod look;
#[cfg(test)]
mod tests;

use std::cell::OnceCell;
use std::rc::Rc;

use gpui::base::{ElementExt as _, Switch as BaseSwitch, SwitchTrack, spring};
use gpui::component::ActiveTheme as _;
use gpui::prelude::*;
use gpui::{
    App, BoxShadow, Div, ElementId, FontWeight, SharedString, StyleRefinement, Window, div, point,
    px,
};

use self::look::{FocusArea, SwitchLook, SwitchPaint, SwitchStates, Thumb, switch_look};
use crate::Skin;
use crate::draw::{GROUP, focus_rings, palette};
use crate::skin::text_size;
use crate::tooltip::{Control, tooltip};

/// How tests find the track.
const TRACK_SELECTOR: &str = "native-skin-switch-track";
/// How tests find the thumb.
const THUMB_SELECTOR: &str = "native-skin-switch-thumb";
/// How tests find the label.
const LABEL_SELECTOR: &str = "native-skin-switch-label";

type ChangeHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// An on/off switch that looks like the system's. The builder methods have the names of
/// those of GPUI Kit's switch.
///
/// The application holds the value: [`Switch::on_change`] reports the new one, and the
/// application gives it back through [`Switch::checked`].
///
/// [`Styled`] methods apply on top of the skin's look.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    label: Option<SharedString>,
    disabled: bool,
    skin: Option<Skin>,
    tooltip: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler>,
    style: StyleRefinement,
}

impl Switch {
    /// A switch with this id, off and without a label.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            label: None,
            disabled: false,
            skin: None,
            tooltip: None,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Whether the switch is on.
    #[must_use]
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// Sets the text after the switch. A click on it switches too.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Whether the switch ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Gives this switch a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the text shown while the pointer rests on the switch.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    /// Sets the name a screen reader announces, when the label is not it. A switch
    /// without a label needs one.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Calls `handler` with the new value on a click, and on Enter or Space while the
    /// switch has focus.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for Switch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = switch_look(skin, palette(cx));
        look.text_size = text_size(skin, look.text_size, cx);
        let checked = self.checked;
        let disabled = self.disabled;
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        // Like the systems, show the ring only to those who move with the keyboard.
        let ring = !disabled && focus_handle.is_focused(window) && window.last_input_was_keyboard();

        // The thumb slides, and turns around if switched again on its way. The spring runs
        // over the share of the way, so that a change of skin moves the thumb at once.
        let position = spring(
            (self.id.clone(), "thumb"),
            if checked { 1.0_f32 } else { 0. },
            cx.theme().motion_tokens().spring_move.with_epsilon(0.005),
            window,
            cx,
        );

        let name = self.accessibility_label.or_else(|| self.label.clone());
        let color = if disabled {
            look.text_disabled
        } else {
            look.text
        };

        let mut switch = BaseSwitch::new(self.id.clone())
            .checked(checked)
            .disabled(disabled)
            .track_focus(&focus_handle)
            .group(GROUP)
            .relative()
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap(px(look.gap))
            .cursor_default()
            .whitespace_nowrap()
            .text_size(px(look.text_size))
            .font_weight(FontWeight::NORMAL)
            .text_color(color);

        if let Some(name) = name {
            switch = switch.accessibility_label(name);
        }
        if let Some(handler) = self.on_change {
            switch = switch.on_change(move |next, _, window, cx| handler(&next, window, cx));
        }
        if let Some(text) = self.tooltip {
            // The switch as this frame draws it, for its tooltip.
            let control = Rc::new(OnceCell::new());
            let drawn = control.clone();
            switch = switch
                .on_prepaint(move |bounds, window, _| {
                    drawn.get_or_init(|| Control {
                        bounds,
                        font: window.text_style().font_family,
                    });
                })
                .tooltip(move |window, cx| {
                    let control = control.get().cloned().unwrap_or_default();
                    tooltip(skin, text.clone(), control, window, cx)
                });
        }
        switch.style().refine(&self.style);

        let around = look.focus_around.filter(|_| ring);
        switch
            .child(
                track(&self.id, &look, checked, disabled, position).children(
                    (ring && look.focus_around.is_none())
                        .then(|| focus_rings(look.height / 2., look.border, look.focus))
                        .into_iter()
                        .flatten(),
                ),
            )
            .children(self.label.map(|label| {
                div()
                    .debug_selector(|| LABEL_SELECTOR.to_owned())
                    .line_height(px(look.height))
                    .child(label)
            }))
            .children(around.map(|area| ring_around(&look, area)))
    }
}

/// The track with the thumb in it.
fn track(
    id: &ElementId,
    look: &SwitchLook,
    checked: bool,
    disabled: bool,
    position: f32,
) -> SwitchTrack {
    let states = if checked { look.on } else { look.off };
    let rest = if disabled {
        states.disabled
    } else {
        states.rest
    };
    SwitchTrack::new((id.clone(), "track"))
        .debug_selector(|| TRACK_SELECTOR.to_owned())
        .relative()
        .flex_shrink_0()
        .w(px(look.width))
        .h(px(look.height))
        .rounded(px(look.height / 2.))
        .when(look.border > 0., |this| {
            this.border(px(look.border)).border_color(rest.border)
        })
        .bg(rest.track)
        .when(!disabled, |this| {
            this.group_hover(GROUP, |style| {
                style
                    .bg(states.hover.track)
                    .border_color(states.hover.border)
            })
            .group_active(GROUP, |style| {
                style
                    .bg(states.pressed.track)
                    .border_color(states.pressed.border)
            })
        })
        .child(thumb(look, rest, states, disabled, position))
}

/// The thumb, whose size and color follow the pointer on the whole control.
fn thumb(
    look: &SwitchLook,
    rest: SwitchPaint,
    states: SwitchStates,
    disabled: bool,
    position: f32,
) -> impl IntoElement + use<> {
    // Absolute positions count from inside the track's border.
    let place = |thumb: Thumb| {
        (
            px(thumb.width),
            px(thumb.height),
            px(look.thumb_left(thumb, position) - look.border),
            px((look.height - thumb.height) / 2. - look.border),
        )
    };
    let (width, height, left, top) = place(look.thumb);
    let hover = place(look.thumb_hover);
    let pressed = place(look.thumb_pressed);
    div()
        // Only an element with an id can follow a group's pressed state.
        .id("thumb")
        .debug_selector(|| THUMB_SELECTOR.to_owned())
        .absolute()
        .w(width)
        .h(height)
        .left(left)
        .top(top)
        .rounded_full()
        .bg(rest.thumb)
        .when_some(look.thumb_shadow.filter(|_| !disabled), |this, shadow| {
            this.shadow(vec![BoxShadow {
                color: shadow.color,
                offset: point(px(0.), px(shadow.offset_y)),
                blur_radius: px(shadow.blur),
                spread_radius: px(0.),
                inset: false,
            }])
        })
        .when(!disabled, |this| {
            this.group_hover(GROUP, move |style| {
                let (width, height, left, top) = hover;
                style
                    .w(width)
                    .h(height)
                    .left(left)
                    .top(top)
                    .bg(states.hover.thumb)
            })
            .group_active(GROUP, move |style| {
                let (width, height, left, top) = pressed;
                style
                    .w(width)
                    .h(height)
                    .left(left)
                    .top(top)
                    .bg(states.pressed.thumb)
            })
        })
}

/// The focus ring around the whole control, label included.
fn ring_around(look: &SwitchLook, area: FocusArea) -> Div {
    // The rings go `reach` past their parent, so the parent makes up the rest.
    let reach = look.focus.offset + look.focus.width;
    div()
        .absolute()
        .top(px(reach - area.y))
        .bottom(px(reach - area.y))
        .left(px(reach - area.x))
        .right(px(reach - area.x))
        .children(focus_rings(area.radius, 0., look.focus))
}
