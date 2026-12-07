//! What `Input` and `Textarea` share: the frame around a state of GPUI Kit, what the state
//! is told to draw with, and the menu of a right press.

use std::rc::Rc;

use gpui::base::input::{
    IndentInline, InputAccessibility, InputBaseState, InputEditorStyle, InputModeKind,
    OutdentInline,
};
use gpui::base::{InputBase, RoleOverride};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, Div, Edges, ElementId, Entity, FocusHandle, Focusable as _, Hsla,
    KeyDownEvent, MouseButton, Role, SharedString, StyleRefinement, Window, div, px, relative,
};

use super::FIELD_SELECTOR;
use super::look::{FieldPaint, InputLook};
use super::menu;
use crate::Skin;
use crate::draw::{focus_rings, overlay, palette};
use crate::menu::commands::{self, CommandMenu, Opening};
use crate::menu::look::commands_look;
use crate::menu::place::At;
use crate::menu::rows;
use crate::scroll;
use crate::scroll::look::scrollbar_look;
use crate::skin::text_size;
use crate::tooltip::{Tooltip, TooltipExt as _};

/// Whether a field has one line or several.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// One line, in a frame of the skin's height.
    Line,
    /// As tall as the state's rows. The editor has the padding, so that its scrollbar
    /// lies at the frame's edge.
    Area,
}

/// One field about to be drawn.
pub(crate) struct Field<M: InputModeKind> {
    pub(crate) state: Entity<InputBaseState<M>>,
    pub(crate) shape: Shape,
    pub(crate) disabled: bool,
    pub(crate) skin: Skin,
    pub(crate) look: InputLook,
    pub(crate) tooltip: Option<SharedString>,
    pub(crate) aria_label: Option<SharedString>,
    pub(crate) style: StyleRefinement,
    /// What stands in the frame after the text of a field of one line, such as the
    /// buttons of a number.
    pub(crate) trailing: Vec<AnyElement>,
}

impl<M: InputModeKind> Field<M> {
    pub(crate) fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement + use<M> {
        let Self {
            state,
            shape,
            disabled,
            skin,
            look,
            tooltip,
            aria_label,
            style,
            trailing,
        } = self;
        // A disabled field is no stop for Tab.
        let focus = state.focus_handle(cx).tab_stop(!disabled);
        // Its menu having the focus, the field still has it to the eye.
        let focused = !disabled && state.read(cx).has_selection_focus(window, cx);
        let menu = window.use_keyed_state(
            ElementId::from(("native-skin-input-menu", state.entity_id())),
            cx,
            CommandMenu::new,
        );
        follow_presses(&state, focus, skin, &menu, cx);
        let paint = if disabled {
            look.disabled
        } else if focused {
            look.focused
        } else {
            look.rest
        };
        project(&state, &look, paint, disabled, aria_label, cx);
        if shape == Shape::Area {
            lay_out_area(&state, skin, &look, cx);
        }

        let mut field = frame(&state, shape, disabled, focused, &look, paint);
        if shape == Shape::Area && !disabled {
            field = leave_by_keyboard(field, skin);
        }
        if let Some(text) = tooltip {
            field = field.native_tooltip(Tooltip::new(text).skin(skin));
        }
        field.style().refine(&style);

        let menu = if disabled {
            Vec::new()
        } else {
            let mut look = commands_look(skin, palette(cx));
            look.menu.text_size = text_size(skin, look.menu.text_size, cx);
            rows::render(&menu, &look, window, cx)
        };

        field
            .child(border(&look, paint))
            .children(underline(&look, paint))
            .map(|this| match shape {
                Shape::Line if trailing.is_empty() => this.child(state),
                Shape::Line => this
                    .child(div().flex_1().min_w_0().child(state))
                    .children(trailing),
                // The editor fills what height the frame has, and is at least its rows.
                Shape::Area => this.child(div().relative().flex_1().child(state)),
            })
            .children(
                look.focus_edge
                    .filter(|_| focused)
                    .map(|color| overlay(look.radius, 0., 0.).border_1().border_color(color)),
            )
            .children(
                look.ring
                    .filter(|_| focused)
                    .map(|ring| focus_rings(look.radius, 0., ring))
                    .into_iter()
                    .flatten(),
            )
            .children(menu)
    }
}

/// The frame of a field in the state `paint`: shape, colors, text and presses.
fn frame<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    shape: Shape,
    disabled: bool,
    focused: bool,
    look: &InputLook,
    paint: FieldPaint,
) -> InputBase {
    // GPUI Kit's field fades the text of a disabled one by half.
    let text = if disabled {
        doubled(paint.text)
    } else {
        paint.text
    };
    let hover = look.hover.background;
    let editor = state.clone();
    InputBase::new(ElementId::from((FIELD_SELECTOR, state.entity_id())))
        .semantic_owner(state.entity_id())
        .focused(focused)
        .disabled(disabled)
        // The editor in it is what a screen reader meets.
        .role(RoleOverride::Presentational)
        .relative()
        .flex()
        .w_full()
        .min_w_0()
        .rounded(px(look.radius))
        .bg(paint.background)
        .text_color(text)
        .text_size(px(look.text_size))
        .font_weight(look.text_weight)
        .debug_selector(|| FIELD_SELECTOR.to_owned())
        .map(|this| match shape {
            Shape::Line => this
                .items_center()
                .h(px(look.height))
                .pl(px(look.padding_left))
                .pr(px(look.padding_right)),
            Shape::Area => this.flex_col(),
        })
        // Of the text's size, so that an application's larger text has taller lines.
        // GPUI rounds a line to whole pixels.
        .line_height(relative(1.3))
        .when(!disabled, |this| {
            this.cursor_text()
                // The padding gives focus too. The text takes its own presses.
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    if !window.default_prevented() {
                        if !editor.focus_handle(cx).is_focused(window) {
                            editor.update(cx, |state, cx| state.focus(window, cx));
                        }
                        window.prevent_default();
                    }
                })
        })
        .when(disabled, |this| {
            this.cursor_default()
                .capture_any_mouse_down(|_, _, cx| cx.stop_propagation())
        })
        .when(!disabled && !focused, |this| {
            this.hover(move |style| style.bg(hover))
        })
}

/// Gives the keyboard a way out of a field of several lines, where GPUI Kit's textarea
/// keeps Tab and Shift+Tab to indent: each system's own way (`reference/textarea.md`).
fn leave_by_keyboard(field: InputBase, skin: Skin) -> InputBase {
    if tab_leaves(skin) {
        // Before the editor, which would indent.
        field
            .capture_action(|_: &IndentInline, window: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                window.focus_next(cx);
            })
            .capture_action(|_: &OutdentInline, window: &mut Window, cx: &mut App| {
                cx.stop_propagation();
                window.focus_prev(cx);
            })
    } else {
        // A key binding of the application's for Ctrl+Tab comes before this.
        field.on_key_down(|event: &KeyDownEvent, window, cx| {
            let keys = event.keystroke.modifiers;
            if event.keystroke.key == "tab" && keys.control && !keys.alt && !keys.platform {
                cx.stop_propagation();
                if keys.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
            }
        })
    }
}

/// Whether Tab itself leaves a field of several lines, as in Windows. In the others it
/// indents, and Ctrl+Tab leaves.
fn tab_leaves(skin: Skin) -> bool {
    match skin {
        #[cfg(feature = "windows")]
        Skin::Windows => true,
        #[cfg(any(feature = "macos", feature = "adwaita"))]
        _ => false,
    }
}

/// Opens `menu` when the state asks for the menu of the field.
fn follow_presses<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    owner: FocusHandle,
    skin: Skin,
    menu: &Entity<CommandMenu>,
    cx: &mut App,
) {
    // Weak: the application's state must not keep the menu of a field that is gone, and
    // its own handler not itself.
    let menu = menu.downgrade();
    let field = state.downgrade();
    state.update(cx, |state, _| {
        state.on_context_menu(Rc::new(move |_, can, position, window, cx| {
            if let Some(menu) = menu.upgrade() {
                // The state is released while this runs, so it can be read.
                let has_value = field
                    .upgrade()
                    .is_some_and(|state| !state.read(cx).value().is_empty());
                let opening = Opening {
                    entries: menu::entries(skin, can, has_value, cx).into(),
                    at: At::Pointer(position),
                    owner: owner.clone(),
                    skin,
                    by_keyboard: false,
                    ends: None,
                };
                commands::open(&menu, opening, window, cx);
            }
        }));
    });
}

/// Gives the editor of several lines its padding and the skin's scrollbar.
fn lay_out_area<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    skin: Skin,
    look: &InputLook,
    cx: &mut App,
) {
    let vertical = px(look.padding_vertical());
    let paddings = Edges {
        top: vertical,
        right: px(look.padding_right),
        bottom: vertical,
        left: px(look.padding_left),
    };
    let scrollbar = scroll::renderer(state.entity_id(), scrollbar_look(skin, palette(cx)));
    state.update(cx, |state, _| {
        state.set_editor_paddings(paddings);
        state.set_scrollbar_renderer(Some(scrollbar));
    });
}

/// A color that is `color` once GPUI Kit's field has faded it by half.
fn doubled(color: Hsla) -> Hsla {
    Hsla {
        a: (color.a * 2.).min(1.),
        ..color
    }
}

/// Tells the state what the editor in the field draws with, and what it is to a screen
/// reader.
fn project<M: InputModeKind>(
    state: &Entity<InputBaseState<M>>,
    look: &InputLook,
    paint: FieldPaint,
    disabled: bool,
    label: Option<SharedString>,
    cx: &mut App,
) {
    let placeholder_color = if disabled {
        doubled(paint.placeholder)
    } else {
        paint.placeholder
    };
    let style = InputEditorStyle {
        foreground: paint.text,
        muted_foreground: placeholder_color,
        selection: look.selection,
        caret: look.caret,
        ..InputEditorStyle::default()
    };
    state.update(cx, |state, cx| {
        let presentation = state.presentation();
        let placeholder = Some(presentation.placeholder().clone()).filter(|text| !text.is_empty());
        // A placeholder made from a mask, such as `(___) ___-____`, names nothing.
        let named = placeholder
            .clone()
            .filter(|text| presentation.mask_placeholder() != Some(text.as_ref()));
        let role = role(presentation.is_masked(), presentation.is_multi_line());
        state.set_accessibility(
            InputAccessibility::new(Some(role))
                .with_label(label.or(named))
                .with_placeholder(placeholder),
        );
        state.set_editor_style(style);
        state.set_disabled(disabled, cx);
    });
}

/// What the editor is to a screen reader.
fn role(masked: bool, multi_line: bool) -> Role {
    if masked {
        Role::PasswordInput
    } else if multi_line {
        Role::MultilineTextInput
    } else {
        Role::TextInput
    }
}

/// The line around the field.
fn border(look: &InputLook, paint: FieldPaint) -> Div {
    overlay(look.radius, 0., look.border_outset)
        .border_1()
        .border_color(paint.border)
}

/// The line along the bottom of the field.
fn underline(look: &InputLook, paint: FieldPaint) -> Option<Div> {
    paint.underline.map(|(width, color)| {
        overlay(look.radius, 0., 0.)
            .border_b(px(width))
            .border_color(color)
    })
}

#[cfg(test)]
mod tests {
    use gpui::Role;

    use super::role;

    #[test]
    fn a_screen_reader_is_told_the_kind_of_field() {
        assert_eq!(role(false, false), Role::TextInput);
        assert_eq!(role(false, true), Role::MultilineTextInput);
        assert_eq!(role(true, false), Role::PasswordInput);
    }
}
