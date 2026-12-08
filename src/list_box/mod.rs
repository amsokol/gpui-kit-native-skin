//! A list in a frame, one of its rows chosen: [`gpui::base::Tree`] behaves, this module
//! draws.

mod look;
#[cfg(test)]
mod tests;

use gpui::base::{LayoutDirection, Scrollbar, Tree};
use gpui::component::{Icon, IconName, Sizable as _};
use gpui::prelude::*;
use gpui::{
    App, Div, ElementId, Focusable as _, Role, SharedString, StyleRefinement, Window, div, px,
};

use self::look::{Face, ListLook, TextLook, list_look};
use crate::Skin;
use crate::chooser::{self, ChangeHandler, RowRing};
use crate::draw::{focus_rings, palette};
use crate::scroll;
use crate::scroll::look::scrollbar_look;
use crate::skin::text_size;

/// How tests find the list and its parts. A row's is followed by `-` and its place.
const LIST_SELECTOR: &str = "native-skin-list-box";
const ROW_SELECTOR: &str = "native-skin-list-row";
const ICON_SELECTOR: &str = "native-skin-list-icon";
const PILL_SELECTOR: &str = "native-skin-list-pill";

/// A row of a [`ListBox`]: the value it stands for and a title, with a description and an
/// icon if you give them.
#[derive(Clone)]
pub struct ListRow<T> {
    value: T,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
}

impl<T> ListRow<T> {
    /// A row that chooses `value`, named by `title`.
    pub fn new(value: T, title: impl Into<SharedString>) -> Self {
        Self {
            value,
            title: title.into(),
            description: None,
            icon: None,
        }
    }

    /// Sets the smaller text under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Sets the icon at the start of the row.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }
}

/// A list in a frame to choose one row of, as the system's: a table on macOS, a
/// `ListView` on Windows, a framed list on GNOME.
///
/// The application owns the chosen row: it gives its value with [`ListBox::selected`] and
/// takes the new one in [`ListBox::on_change`]. A click and the arrows Up and Down choose.
///
/// The list is as wide and as high as what holds it, and scrolls; [`Styled`] methods,
/// such as a height, apply on top of the skin's look. All rows are of one height: with a
/// description on any, all have room for two lines, and with an icon on any, all leave
/// room for one.
///
/// ```
/// use gpui_kit_native_skin::{ListBox, ListRow};
/// use gpui::{Styled as _, px};
///
/// ListBox::new("fruits")
///     .row(ListRow::new(1, "Apple").description("Red"))
///     .row(ListRow::new(2, "Banana"))
///     .selected(1)
///     .h(px(240.));
/// ```
#[derive(IntoElement)]
pub struct ListBox<T: Clone + PartialEq + 'static> {
    id: ElementId,
    rows: Vec<ListRow<T>>,
    selected: Option<T>,
    skin: Option<Skin>,
    accessibility_label: Option<SharedString>,
    on_change: Option<ChangeHandler<T>>,
    style: StyleRefinement,
}

impl<T: Clone + PartialEq + 'static> ListBox<T> {
    /// A list with this id, empty until it gets rows.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rows: Vec::new(),
            selected: None,
            skin: None,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Adds a row.
    #[must_use]
    pub fn row(mut self, row: ListRow<T>) -> Self {
        self.rows.push(row);
        self
    }

    /// Adds these rows.
    #[must_use]
    pub fn rows(mut self, rows: impl IntoIterator<Item = ListRow<T>>) -> Self {
        self.rows.extend(rows);
        self
    }

    /// Sets the chosen row. A value that no row has marks none.
    #[must_use]
    pub fn selected(mut self, value: T) -> Self {
        self.selected = Some(value);
        self
    }

    /// Gives this list a skin of its own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the name a screen reader announces.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Calls `handler` with the value of a row chosen by the pointer or the keyboard,
    /// when it differs from the one before.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(&T, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(std::rc::Rc::new(handler));
        self
    }
}

impl<T: Clone + PartialEq + 'static> Styled for ListBox<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What one row shows.
struct Shown {
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
}

/// How the rows of one frame are drawn.
struct Rows {
    look: ListLook,
    shown: Vec<Shown>,
    height: f32,
    /// Whether any row has an icon.
    icons: bool,
    mirrored: bool,
    /// Whether the list has the focus.
    focused: bool,
    /// When the keyboard moved the focus to the list.
    ring: Option<RowRing>,
}

/// One line of text that ends in "…" where it does not fit.
fn line(text: TextLook, content: SharedString) -> Div {
    div()
        .w_full()
        .overflow_hidden()
        .text_ellipsis()
        .text_size(px(text.size))
        .line_height(px(text.line))
        .child(content)
}

impl Rows {
    /// The row at `index`, with the margin around what it paints.
    fn row(&self, index: usize, chosen: bool) -> Div {
        let look = &self.look;
        let face = match (chosen, self.focused) {
            (false, _) => look.item,
            (true, false) => look.chosen,
            (true, true) => look.focused,
        };
        let ring = self.ring.and_then(|ring| ring.at(index, chosen));
        let plate = div()
            .id("row")
            .debug_selector(move || format!("{ROW_SELECTOR}-{index}"))
            .relative()
            .flex()
            .when(self.mirrored, Styled::flex_row_reverse)
            .items_center()
            .gap(px(look.icon_gap))
            .h(px(self.height))
            .map(|this| {
                let (left, right) = if self.mirrored {
                    (look.padding_end, look.padding_start)
                } else {
                    (look.padding_start, look.padding_end)
                };
                this.pl(px(left)).pr(px(right))
            })
            .rounded(px(look.row_radius))
            .bg(face.background)
            .text_color(face.title)
            .hover(|style| style.bg(face.hover))
            .active(|style| style.bg(face.pressed))
            .children(
                self.shown
                    .get(index)
                    .map(|shown| self.parts(index, shown, face))
                    .into_iter()
                    .flatten(),
            )
            .children(look.pill.filter(|_| chosen).map(|color| {
                div()
                    .debug_selector(move || format!("{PILL_SELECTOR}-{index}"))
                    .absolute()
                    .map(|this| {
                        if self.mirrored {
                            this.right_0()
                        } else {
                            this.left_0()
                        }
                    })
                    .top(px((self.height - 16.) / 2.))
                    .w(px(3.))
                    .h(px(16.))
                    .rounded(px(1.5))
                    .bg(color)
            }));
        div()
            .w_full()
            .px(px(look.margin_x))
            .py(px(look.margin_y))
            .child(
                div().relative().child(plate).children(
                    ring.map(|ring| focus_rings(look.row_radius, 0., ring))
                        .into_iter()
                        .flatten(),
                ),
            )
    }

    /// The icon, or the room of one, and the text of a row.
    fn parts(&self, index: usize, shown: &Shown, face: Face) -> impl Iterator<Item = Div> {
        let look = &self.look;
        let icon = self.icons.then(|| {
            div()
                .flex()
                .flex_none()
                .justify_center()
                .w(px(look.icon_size))
                .text_color(face.icon)
                .children(shown.icon.clone().map(|name| {
                    div()
                        .debug_selector(move || format!("{ICON_SELECTOR}-{index}"))
                        .child(Icon::new(name).with_size(px(look.icon_size)))
                }))
        });
        let words = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(px(look.text_gap))
            .when(self.mirrored, Styled::text_right)
            .child(line(look.title, shown.title.clone()))
            .children(
                shown
                    .description
                    .clone()
                    .map(|text| line(look.description, text).text_color(face.description)),
            );
        icon.into_iter().chain([words])
    }
}

impl<T: Clone + PartialEq + 'static> RenderOnce for ListBox<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = list_look(skin, palette(cx));
        look.set_text_size(text_size(skin, look.title.size, cx));
        let selected = self
            .selected
            .as_ref()
            .and_then(|selected| self.rows.iter().position(|row| row.value == *selected));
        let (values, shown): (Vec<T>, Vec<Shown>) = self
            .rows
            .into_iter()
            .map(|row| {
                let shown = Shown {
                    title: row.title,
                    description: row.description,
                    icon: row.icon,
                };
                (row.value, shown)
            })
            .unzip();
        let count = shown.len();
        let labels = shown.iter().map(|row| row.title.clone()).collect();
        let choose = chooser::choose(values, self.on_change);
        let tree = chooser::tree(self.id.clone(), labels, selected, choose, window, cx);

        // The tree's focus is no tab stop of its own. Said here, it holds for every
        // clone of the handle, the one the tree tracks too.
        let focus = tree.focus_handle(cx).tab_stop(true);
        let focused = focus.is_focused(window);
        let rows = Rows {
            look,
            height: look.row_height(shown.iter().any(|row| row.description.is_some())),
            icons: shown.iter().any(|row| row.icon.is_some()),
            shown,
            mirrored: LayoutDirection::global(cx).is_rtl(),
            focused,
            ring: look
                .ring
                .filter(|_| focused && window.last_input_was_keyboard())
                .map(|ring| RowRing::new(ring, &tree, cx)),
        };
        let handle = tree.read(cx).scroll_handle().clone();
        let bar = scrollbar_look(skin, palette(cx));

        let mut frame = div()
            .id(self.id)
            .debug_selector(|| LIST_SELECTOR.to_owned())
            .role(Role::Group)
            .when_some(self.accessibility_label, |this, label| {
                this.aria_label(label)
            })
            .relative()
            .flex()
            .flex_col()
            .w_full()
            .h_full()
            .border_1()
            .border_color(look.border)
            .rounded(px(look.radius))
            .bg(look.background)
            .overflow_hidden()
            .whitespace_nowrap()
            .cursor_default();
        gpui::Refineable::refine(frame.style(), &self.style);

        chooser::arrows(frame, &tree, count)
            .child(
                Tree::new(&tree)
                    .size_full()
                    // The list clips to its edges: padding inside them leaves room for
                    // the focus ring of the first and the last row.
                    .list_style(
                        StyleRefinement::default()
                            .size_full()
                            .py(px(look.padding_y)),
                    )
                    .item(move |index, _, entry, _, _| {
                        rows.row(index, entry.is_selected()).into_any_element()
                    }),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .bottom_0()
                    .left_0()
                    .child(
                        Scrollbar::vertical(&handle)
                            .id("scrollbar")
                            .styles(|styles| scroll::styled(styles, bar)),
                    ),
            )
    }
}
