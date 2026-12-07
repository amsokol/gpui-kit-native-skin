//! What a dialog and an alert are drawn of, and when they have the focus.

use std::time::Duration;

use gpui::base::actions::{Cancel, Confirm};
use gpui::base::motion::{Presence, Transition};
use gpui::base::{
    AlertDialog as BaseAlertDialog, Dialog as BaseDialog, DialogChangeReason,
    DialogClose as BaseDialogClose,
};
use gpui::component::{Icon, IconName, Sizable as _, window_corner_radii, window_paddings};
use gpui::prelude::*;
use gpui::{
    Action, AnyElement, App, Div, ElementId, Entity, FocusHandle, Pixels, SharedString, Size,
    Stateful, Window, anchored, deferred, div, point, px, relative, size,
};

use super::alert::Alert;
use super::look::{CloseLook, DialogLook, FooterLook, Row, dialog_look};
use super::{Common, DialogLabels, OpenChange};
use crate::button::ring_shown;
use crate::draw::{focus_rings, palette};
use crate::look::{FocusRing, look};
use crate::modal::{self, Modal};
use crate::skin::text_size;
use crate::{Button, Skin};

/// How far a dialog stays from the edges of a window too small for it.
const MARGIN: f32 = 16.;

/// The priority of what keeps the pointer off the window, under the dialog's own of 10.
const BLOCKER_PRIORITY: usize = 9;

/// Which of the two is drawn.
pub(super) enum Kind {
    Plain { overlay_closable: bool },
    Alert(Alert),
}

/// How the dialog is drawn this frame.
struct Frame {
    open: bool,
    /// How much of the dialog has appeared, 1 once it has.
    shown: f32,
    skin: Skin,
    look: DialogLook,
    state: Entity<State>,
}

/// What a dialog keeps from frame to frame.
struct State {
    /// The dialog itself, which has the focus when it opens.
    focus: FocusHandle,
    /// Where the buttons of an alert send their actions from.
    anchor: FocusHandle,
    close: FocusHandle,
    /// What had the focus before the dialog opened.
    previous: Option<FocusHandle>,
    was_open: bool,
    /// Whether the focus has been given back for a close that is yet to be drawn.
    given_back: bool,
    opened_by_trigger: bool,
    /// Held while the dialog is open.
    modal: Option<Modal>,
}

pub(super) fn render(
    mut common: Common,
    kind: Kind,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let state = window.use_keyed_state(
        ElementId::from((common.id.clone(), "state")),
        cx,
        |_, cx| State {
            focus: cx.focus_handle(),
            anchor: cx.focus_handle(),
            close: cx.focus_handle(),
            previous: None,
            was_open: false,
            given_back: false,
            opened_by_trigger: false,
            modal: None,
        },
    );
    let open = common.handle.as_ref().map_or_else(
        || common.open || state.read(cx).opened_by_trigger,
        gpui::base::DialogHandle::is_open,
    );
    follow_focus(&state, open, window, cx);

    let skin = common.skin.unwrap_or_else(|| crate::skin(cx));
    let mut look = dialog_look(skin, matches!(kind, Kind::Alert(_)), palette(cx));
    look.title_size = text_size(skin, look.title_size, cx);
    look.text_size = text_size(skin, look.text_size, cx);

    // Only the opening is animated: a closed dialog is not drawn at all.
    let motion = if open {
        look.motion.clone()
    } else {
        Transition::new(Duration::ZERO)
    };
    let shown = Presence::new(ElementId::from((common.id.clone(), "motion")), open)
        .transition(motion)
        .sample(window, cx)
        .progress;

    let trigger = common
        .trigger
        .take()
        .map(|button| opening(button, &common, &state));
    let frame = Frame {
        open,
        shown,
        skin,
        look,
        state,
    };
    let host = host(common, kind, &frame, window, cx);
    match trigger {
        None => host.into_any_element(),
        Some(trigger) => div()
            .flex()
            .flex_col()
            .child(trigger)
            .child(host)
            .into_any_element(),
    }
}

/// Makes `button` open the dialog.
fn opening(button: Button, common: &Common, state: &Entity<State>) -> Button {
    let handle = common.handle.clone();
    let changed = common.on_open_change.clone();
    let state = state.clone();
    button.then_on_click(move |window, cx| {
        if let Some(handle) = &handle {
            handle.open(window, cx);
            return;
        }
        state.update(cx, |state, cx| {
            state.opened_by_trigger = true;
            cx.notify();
        });
        if let Some(changed) = &changed {
            changed(true, DialogChangeReason::TriggerPress, window, cx);
        }
    })
}

/// Moves the focus into a dialog that opens, and back when it closes.
fn follow_focus(state: &Entity<State>, open: bool, window: &mut Window, cx: &mut App) {
    let (was_open, given_back, focus, previous) = {
        let state = state.read(cx);
        (
            state.was_open,
            state.given_back,
            state.focus.clone(),
            state.previous.clone(),
        )
    };
    if open == was_open && !given_back {
        return;
    }
    if open != was_open {
        let modal = open.then(|| modal::register(window, cx));
        state.update(cx, |state, _| state.modal = modal);
    }
    let focused = window.focused(cx);
    state.update(cx, |state, _| {
        state.was_open = open;
        state.given_back = false;
        if open && !was_open {
            state.previous.clone_from(&focused);
        }
    });
    if open {
        // Also when the application kept open a dialog it was told to close.
        window.defer(cx, move |window, cx| {
            if !focus.contains_focused(window, cx) {
                focus.focus(window, cx);
            }
        });
    } else if !given_back && (focused.is_none() || focus.contains_focused(window, cx)) {
        // Closed by the application: unless it has put the focus somewhere itself.
        if let Some(previous) = previous {
            window.defer(cx, move |window, cx| previous.focus(window, cx));
        }
    }
}

/// Gives the focus back as the user closes the dialog, which also works when the
/// application then no longer draws it.
fn give_back(state: &Entity<State>, window: &mut Window, cx: &mut App) {
    let previous = state.read(cx).previous.clone();
    state.update(cx, |state, _| state.given_back = true);
    if let Some(previous) = previous {
        previous.focus(window, cx);
    }
    window.refresh();
}

/// The overlay over the window, which `gpui::base` runs.
fn host(
    common: Common,
    kind: Kind,
    frame: &Frame,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let Frame {
        open, shown, state, ..
    } = frame;
    let (open, shown) = (*open, *shown);
    let id = common.id.clone();
    let focus = state.read(cx).focus.clone();
    let paddings = window_paddings(window);
    let view = window.viewport_size();
    let view = size(
        view.width - paddings.left - paddings.right,
        view.height - paddings.top - paddings.bottom,
    );
    let label = common
        .accessibility_label
        .clone()
        .or_else(|| common.title.clone());
    let description = match &kind {
        Kind::Alert(alert) => alert.description.clone(),
        Kind::Plain { .. } => None,
    };
    let changed = changed(state, common.on_open_change.clone());
    let handle = common.handle.clone();
    let keyboard = common.keyboard;
    let (on_ok, on_cancel, on_close) = (
        common.on_ok.clone(),
        common.on_cancel.clone(),
        common.on_close.clone(),
    );

    let overlay_closable = matches!(
        kind,
        Kind::Plain {
            overlay_closable: true
        }
    );
    let alert = matches!(kind, Kind::Alert(_));
    let parts = open.then(|| {
        let radii = window_corner_radii(window, cx);
        let backdrop = div()
            .debug_selector(|| "native-skin-dialog-backdrop".to_owned())
            .absolute()
            .size_full()
            .rounded_tl(radii.top_left)
            .rounded_tr(radii.top_right)
            .rounded_bl(radii.bottom_left)
            .rounded_br(radii.bottom_right)
            .bg(frame.look.overlay)
            .opacity(shown);
        let popup = surface(common, kind, frame, view, window, cx).opacity(shown);
        (backdrop, popup)
    });

    // Both of `gpui::base`'s dialogs are told the same.
    macro_rules! run {
        ($dialog:expr) => {{
            let state = state.clone();
            let mut dialog = $dialog
                .open(open)
                .on_open_change(changed)
                .focus_handle(focus)
                .close_on_escape(keyboard)
                .top(paddings.top)
                .left(paddings.left)
                .w(view.width)
                .h(view.height)
                .on_ok(move |event, window, cx| on_ok(event, window, cx))
                .on_cancel(move |event, window, cx| on_cancel(event, window, cx))
                .on_close(move |event, window, cx| on_close(event, window, cx))
                .request_close(move |_, window, cx| give_back(&state, window, cx));
            if let Some(handle) = handle {
                dialog = dialog.handle(handle);
            }
            if let Some(label) = label {
                dialog = dialog.accessibility_label(label);
            }
            if let Some(description) = description {
                dialog = dialog.accessibility_description(description);
            }
            if let Some((backdrop, popup)) = parts {
                dialog = dialog.backdrop(backdrop).popup(popup);
            }
            dialog.into_any_element()
        }};
    }
    let dialog = if alert {
        run!(BaseAlertDialog::new(cx))
    } else {
        run!(BaseDialog::new(cx).close_on_backdrop_press(overlay_closable))
    };

    // The base stops presses, but lets the window below still follow the pointer.
    let blocker = open.then(|| {
        deferred(
            anchored()
                .position(point(paddings.left, paddings.top))
                .child(div().w(view.width).h(view.height).occlude()),
        )
        .with_priority(BLOCKER_PRIORITY)
    });
    div().id(id).absolute().children(blocker).child(dialog)
}

/// What `gpui::base` calls when it closes the dialog, before the application's own.
fn changed(
    state: &Entity<State>,
    application: Option<OpenChange>,
) -> impl Fn(bool, DialogChangeReason, &mut Window, &mut App) + 'static {
    let state = state.clone();
    move |open, reason, window, cx| {
        if !open {
            state.update(cx, |state, cx| {
                state.opened_by_trigger = false;
                cx.notify();
            });
        }
        if let Some(application) = &application {
            application(open, reason, window, cx);
        }
    }
}

/// The dialog itself.
fn surface(
    common: Common,
    kind: Kind,
    frame: &Frame,
    view: Size<Pixels>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let Frame {
        skin, look, state, ..
    } = frame;
    let skin = *skin;
    let labels = cx.try_global::<DialogLabels>().cloned().unwrap_or_default();
    let (anchor, close_focus) = {
        let state = state.read(cx);
        (state.anchor.clone(), state.close.clone())
    };
    let closable = common.close_button.unwrap_or(look.close.by_default);
    // GNOME's title is in the bar at the top, with the close button.
    let header = look.header.and_then(|height| {
        (common.title.is_some() || closable).then(|| header(height, common.title.clone(), look))
    });
    let title = if look.header.is_none() {
        common.title.clone()
    } else {
        None
    };

    let mut footer = common.footer;
    let (icon, description) = match kind {
        Kind::Alert(alert) => {
            if footer.is_empty() {
                footer = buttons(&alert, &labels, skin, look, &anchor);
            }
            (alert.icon, alert.description)
        }
        Kind::Plain { .. } => (None, None),
    };
    let body = body(
        icon,
        title,
        description,
        common.content,
        look,
        !footer.is_empty(),
    );
    let close = closable.then(|| {
        let ring = ring_shown(&close_focus, false, window)
            .then(|| self::look(skin, false, palette(cx)).focus);
        close_button(look.close, ring, close_focus, labels.close)
    });

    let margins = px(2. * MARGIN);
    let max_width = (view.width - margins).max(px(0.));
    div()
        .id("native-skin-dialog-surface")
        .debug_selector(|| "native-skin-dialog-surface".to_owned())
        .occlude()
        .relative()
        .flex()
        .flex_col()
        .map(|this| match common.width {
            Some(width) => this.w(width.min(max_width)),
            None => this
                .min_w(px(look.min_width).min(max_width))
                .max_w(px(look.max_width).min(max_width)),
        })
        .min_h(px(look.min_height))
        .max_h((view.height - margins).max(px(0.)))
        .bg(look.background)
        .text_color(look.foreground)
        .rounded(px(look.radius))
        .when_some(look.border, |this, color| {
            this.border_1().border_color(color)
        })
        .shadow(look.shadows.clone())
        .font_family(window.text_style().font_family)
        .text_size(px(look.text_size))
        .line_height(relative(look.line_height))
        .child(div().absolute().size_0().track_focus(&anchor))
        .children(header)
        .child(body)
        .when(!footer.is_empty(), |this| {
            this.child(row(footer, look.footer))
        })
        .children(close)
}

/// GNOME's header bar, with room for the close button on both sides of the title.
fn header(height: f32, title: Option<SharedString>, look: &DialogLook) -> Div {
    div()
        .debug_selector(|| "native-skin-dialog-header".to_owned())
        .flex_shrink_0()
        .h(px(height))
        .flex()
        .items_center()
        .justify_center()
        .px(px(look.close.right + look.close.size + 8.))
        .text_size(px(look.title_size))
        .font_weight(look.title_weight)
        .whitespace_nowrap()
        .overflow_hidden()
        .children(title)
}

/// The icon, the texts and the application's content, which scroll when the window is
/// too low for them.
fn body(
    icon: Option<AnyElement>,
    title: Option<SharedString>,
    description: Option<SharedString>,
    content: Vec<AnyElement>,
    look: &DialogLook,
    has_footer: bool,
) -> Stateful<Div> {
    let bottom = if has_footer {
        look.padding_bottom
    } else {
        look.footer.bottom
    };
    let centered = look.centered;
    div()
        .id("native-skin-dialog-body")
        .debug_selector(|| "native-skin-dialog-body".to_owned())
        .flex()
        .flex_col()
        .flex_auto()
        .min_h_0()
        .overflow_y_scroll()
        .gap(px(look.gap))
        .pt(px(look.padding_top))
        .px(px(look.padding_x))
        .pb(px(bottom))
        .when_some(look.layer, |this, (background, line)| {
            // Inside the dialog's border.
            let radius = px(look.radius - 1.);
            this.bg(background)
                .border_b_1()
                .border_color(line)
                .rounded_tl(radius)
                .rounded_tr(radius)
        })
        .children(icon.map(|icon| {
            div()
                .flex()
                .when(centered, Styled::justify_center)
                .child(icon)
        }))
        .children(title.map(|title| {
            div()
                .debug_selector(|| "native-skin-dialog-title".to_owned())
                .text_size(px(look.title_size))
                .font_weight(look.title_weight)
                .when(centered, Styled::text_center)
                .child(title)
        }))
        .children(description.map(|description| {
            div()
                .debug_selector(|| "native-skin-dialog-description".to_owned())
                .when(centered, Styled::text_center)
                .child(description)
        }))
        .children(content)
}

/// The OK button of an alert, and Cancel, in the system's order.
fn buttons(
    alert: &Alert,
    labels: &DialogLabels,
    skin: Skin,
    look: &DialogLook,
    anchor: &FocusHandle,
) -> Vec<AnyElement> {
    let button = |name: &'static str, text: SharedString, action: Box<dyn Action>| {
        let anchor = anchor.clone();
        Button::new(name)
            .label(text)
            .skin(skin)
            .shape(look.button)
            .then_on_click(move |window, cx| anchor.dispatch_action(&*action, window, cx))
    };
    let ok = button(
        "native-skin-dialog-ok",
        alert.ok_text.clone().unwrap_or_else(|| labels.ok.clone()),
        Box::new(Confirm { secondary: false }),
    )
    .primary();
    let cancel = alert.show_cancel.then(|| {
        button(
            "native-skin-dialog-cancel",
            alert
                .cancel_text
                .clone()
                .unwrap_or_else(|| labels.cancel.clone()),
            Box::new(Cancel),
        )
    });
    let (first, second) = if look.ok_first {
        (Some(ok), cancel)
    } else {
        (cancel, Some(ok))
    };
    first
        .into_iter()
        .chain(second)
        .map(IntoElement::into_any_element)
        .collect()
}

/// The row of buttons at the bottom.
fn row(buttons: Vec<AnyElement>, look: FooterLook) -> Div {
    let alone = buttons.len() == 1;
    div()
        .debug_selector(|| "native-skin-dialog-footer".to_owned())
        .flex_shrink_0()
        .flex()
        .pt(px(look.top))
        .px(px(look.x))
        .pb(px(look.bottom))
        .gap(px(look.gap))
        .map(|this| match look.row {
            Row::End => this.justify_end(),
            Row::Halves => this,
            Row::Columns => this.flex_wrap_reverse(),
        })
        .when(alone && look.row == Row::Halves, |this| {
            this.child(div().flex_1())
        })
        .children(buttons.into_iter().enumerate().map(|(index, button)| {
            div()
                .id(("native-skin-dialog-button", index))
                .debug_selector(move || format!("native-skin-dialog-button-{index}"))
                .flex()
                .flex_col()
                .when(look.row != Row::End, Styled::flex_1)
                .child(button)
        }))
}

/// The button at the corner, which `gpui::base` makes cancel the dialog.
fn close_button(
    look: CloseLook,
    ring: Option<FocusRing>,
    focus: FocusHandle,
    label: SharedString,
) -> BaseDialogClose {
    BaseDialogClose::new()
        .absolute()
        .top(px(look.top))
        .right(px(look.right))
        .trigger(move |button| {
            button
                .accessibility_label(label)
                .track_focus(&focus)
                .debug_selector(|| "native-skin-dialog-close".to_owned())
                .relative()
                .size(px(look.size))
                .rounded(px(look.radius))
                .cursor_default()
                .bg(look.background)
                .hover(|style| style.bg(look.hover))
                .active(|style| style.bg(look.pressed))
                .child(Icon::new(IconName::Close).with_size(px(look.icon_size)))
                .children(
                    ring.map(|ring| focus_rings(look.radius, 0., ring))
                        .into_iter()
                        .flatten(),
                )
        })
}
