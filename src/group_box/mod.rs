//! A group of settings: rows with a title and a control, under a title of their own.
//! `gpui::base::Button` behaves for a row that opens something. This module draws.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::{Button as BaseButton, LayoutDirection};
use gpui::component::{Icon, IconName, Sizable as _};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, Hsla, MouseButton, SharedString, StyleRefinement,
    Window, div, px,
};

use self::look::{Face, GroupLook, HeaderLook, RowLook, TextLook, group_look};
use crate::Skin;
use crate::button::ring_shown;
use crate::draw::{focus_rings, palette};
use crate::skin::text_size;

/// How tests find the parts. Each is followed by `-` and the place of its item.
const ITEM_SELECTOR: &str = "native-skin-group-item";
const SEPARATOR_SELECTOR: &str = "native-skin-group-separator";
const CHEVRON_SELECTOR: &str = "native-skin-group-chevron";
const HEADER_SELECTOR: &str = "native-skin-group-header";

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// A row of a [`GroupBox`]: a title, with a description under it if it has one, and at
/// the end what [`ParentElement`] methods give it, such as a [`crate::Switch`].
///
/// The row cannot name a control it is given: give the control an accessibility label
/// of its own. A disabled row does not disable its controls either.
pub struct GroupRow {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    icon: Option<IconName>,
    disabled: bool,
    on_click: Option<ClickHandler>,
    controls: Vec<AnyElement>,
}

impl GroupRow {
    /// A row with this id, unlike those of the other rows of its group, and a title.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            icon: None,
            disabled: false,
            on_click: None,
            controls: Vec::new(),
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

    /// Whether the row is dimmed and cannot be pressed.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Makes the whole row a button, with a chevron at its end, that calls `handler` on
    /// a click, Enter or Space. A press on one of the row's controls is the control's
    /// alone.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for GroupRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.controls.extend(elements);
    }
}

enum Item {
    Row(Box<GroupRow>),
    Content(AnyElement),
}

/// A group of rows with a title, drawn as the settings of the system are: a form on
/// macOS, cards on Windows and a boxed list on GNOME. Anything else given with
/// [`ParentElement`] methods is in the group too, in the order of the calls.
///
/// It is as wide as what holds it. [`Styled`] methods apply on top of the skin's look,
/// to the group with its title. The room between two groups is the application's.
///
/// ```
/// use gpui_kit_native_skin::{GroupBox, GroupRow, Switch};
/// use gpui::ParentElement as _;
///
/// GroupBox::new("network").title("Network").row(
///     GroupRow::new("wifi", "Wi-Fi")
///         .description("Home")
///         .child(Switch::new("wifi-switch").accessibility_label("Wi-Fi")),
/// );
/// ```
#[derive(IntoElement)]
pub struct GroupBox {
    id: ElementId,
    title: Option<SharedString>,
    description: Option<SharedString>,
    items: Vec<Item>,
    skin: Option<Skin>,
    style: StyleRefinement,
}

impl GroupBox {
    /// An empty group with this id.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            items: Vec::new(),
            skin: None,
            style: StyleRefinement::default(),
        }
    }

    /// Sets the title above the group.
    #[must_use]
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the text under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds a row.
    #[must_use]
    pub fn row(mut self, row: GroupRow) -> Self {
        self.items.push(Item::Row(Box::new(row)));
        self
    }

    /// Gives the group a skin of its own, in place of [`crate::skin`]. Its controls
    /// keep theirs.
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }
}

impl ParentElement for GroupBox {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.items.extend(elements.into_iter().map(Item::Content));
    }
}

impl Styled for GroupBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The radius of the upper and of the lower corners of the item at `index` of `count`:
/// a card of its own has all four, and in a box only those at its ends do. GPUI clips to
/// rectangles only, so a row's own background has to be rounded as the box is.
fn corners(look: &GroupLook, index: usize, count: usize) -> (f32, f32) {
    let radius = |end: bool| {
        if look.separate || end {
            look.radius
        } else {
            0.
        }
    };
    (radius(index == 0), radius(index + 1 == count))
}

/// Gives `element` the size and colors of a row, or of a card, in the state `face`.
fn framed<E: Styled + FluentBuilder>(
    element: E,
    look: &GroupLook,
    face: Face,
    (top, bottom): (f32, f32),
) -> E {
    let row = look.row;
    element
        .w_full()
        .min_h(px(row.min_height))
        .px(px(row.padding_x))
        .rounded_t(px(top))
        .rounded_b(px(bottom))
        .bg(face.background)
        .when(look.separate, |this| {
            this.border_1().border_color(face.border)
        })
        .text_color(face.title)
        .text_size(px(row.title.size))
        .line_height(px(row.title.line))
        .cursor_default()
}

fn line(text: TextLook, content: SharedString) -> Div {
    div()
        .text_size(px(text.size))
        .line_height(px(text.line))
        .font_weight(text.weight)
        .child(content)
}

/// An icon in `color`, or in the color of the text around it where that is the same, so
/// that it follows the text while the row is pressed.
fn icon(name: IconName, size: f32, color: Hsla, text: Hsla) -> Div {
    div()
        .flex()
        .flex_none()
        .justify_center()
        .when(color != text, |this| this.text_color(color))
        .child(Icon::new(name).with_size(px(size)))
}

/// The title and the description of a row, in the room its icon and controls leave.
fn words(
    row: &RowLook,
    face: Face,
    title: SharedString,
    description: Option<SharedString>,
    mirrored: bool,
) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .py(px(row.text_margin))
        .gap(px(row.text_gap))
        .when(mirrored, Styled::text_right)
        .child(line(row.title, title))
        .children(description.map(|text| line(row.description, text).text_color(face.description)))
}

/// The controls at the end of a row. Those of a row that opens keep their presses.
fn at_end(row: &RowLook, controls: Vec<AnyElement>, clickable: bool, mirrored: bool) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(row.control_gap))
        .map(|this| {
            if mirrored {
                this.flex_row_reverse().mr(px(row.text_end))
            } else {
                this.ml(px(row.text_end))
            }
        })
        .when(clickable, |this| {
            this.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        })
        .children(controls)
}

/// The sign of a row that opens, pointing on.
fn chevron(row: &RowLook, face: Face, index: usize, mirrored: bool) -> Div {
    let name = if mirrored {
        IconName::ChevronLeft
    } else {
        IconName::ChevronRight
    };
    icon(name, row.chevron_size, face.chevron, face.title)
        .debug_selector(|| format!("{CHEVRON_SELECTOR}-{index}"))
        .map(|this| {
            if mirrored {
                this.mr(px(row.chevron_gap))
            } else {
                this.ml(px(row.chevron_gap))
            }
        })
}

/// Lays the parts of a row side by side.
fn laid_out<E: Styled + FluentBuilder>(element: E, row: &RowLook, mirrored: bool) -> E {
    element
        .flex()
        .when(mirrored, Styled::flex_row_reverse)
        .items_center()
        .py(px(row.padding_y))
}

/// A row in its place.
#[derive(IntoElement)]
struct Placed {
    row: Box<GroupRow>,
    look: Rc<GroupLook>,
    index: usize,
    corners: (f32, f32),
    mirrored: bool,
}

impl RenderOnce for Placed {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let GroupRow {
            id,
            title,
            description,
            icon: name,
            disabled,
            on_click,
            controls,
        } = *self.row;
        let (look, index, mirrored) = (self.look, self.index, self.mirrored);
        let row = look.row;
        let face = if disabled { row.disabled } else { row.rest };
        let clickable = on_click.is_some();

        let start = name.map(|name| {
            let (left, right) = if mirrored {
                (row.icon_end, row.icon_start)
            } else {
                (row.icon_start, row.icon_end)
            };
            icon(name, row.icon_size, face.icon, face.title)
                .w(px(row.icon_box + left + right))
                .pl(px(left))
                .pr(px(right))
        });
        let text = words(&row, face, title.clone(), description.clone(), mirrored);
        let end = (!controls.is_empty()).then(|| at_end(&row, controls, clickable, mirrored));
        let sign = clickable.then(|| chevron(&row, face, index, mirrored));
        let parts = start.into_iter().chain([text]).chain(end).chain(sign);
        let selector = move || format!("{ITEM_SELECTOR}-{index}");

        let Some(handler) = on_click else {
            return laid_out(
                framed(div().id(id), &look, face, self.corners),
                &row,
                mirrored,
            )
            .debug_selector(selector)
            .children(parts)
            .into_any_element();
        };
        let focus = window
            .use_keyed_state((id.clone(), "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let ring = ring_shown(&focus, disabled, window);
        let mut button = BaseButton::new(id)
            .track_focus(&focus)
            .disabled(disabled)
            .accessibility_label(title)
            .on_click(move |event, window, cx| handler(event, window, cx));
        if let Some(description) = description {
            button = button.aria_description(description);
        }
        let mut button = laid_out(framed(button, &look, face, self.corners), &row, mirrored)
            .debug_selector(selector)
            .relative();
        if !disabled {
            button = button
                .hover(|style| {
                    style
                        .bg(row.hover.background)
                        .text_color(row.hover.title)
                        .border_color(row.hover.border)
                })
                .active(|style| {
                    style
                        .bg(row.pressed.background)
                        .text_color(row.pressed.title)
                        .border_color(row.pressed.border)
                });
        }
        button
            .children(parts)
            .children(
                ring.then(|| rings(&look, self.corners))
                    .into_iter()
                    .flatten(),
            )
            .into_any_element()
    }
}

/// The focus ring of a row, rounded as the row is.
fn rings(look: &GroupLook, (top, bottom): (f32, f32)) -> impl Iterator<Item = Div> {
    let ring = look.row.focus;
    // How far the ring's outer edge is past the row's.
    let outset = ring.offset + ring.width;
    let around = move |radius: f32| {
        if radius > 0. {
            px(radius + outset)
        } else {
            px(0.)
        }
    };
    let border = if look.separate { 1. } else { 0. };
    focus_rings(look.radius, border, ring)
        .map(move |ring| ring.rounded_t(around(top)).rounded_b(around(bottom)))
}

/// Content that is not a row, in its place.
fn content(child: AnyElement, look: &GroupLook, index: usize, corners: (f32, f32)) -> AnyElement {
    framed(div(), look, look.row.rest, corners)
        .debug_selector(move || format!("{ITEM_SELECTOR}-{index}"))
        .flex()
        .flex_col()
        .justify_center()
        .py(px(look.row.content_padding))
        .child(child)
        .into_any_element()
}

/// The title and the description above the group. `above_items` leaves the room to what
/// is under them.
fn header(
    look: HeaderLook,
    title: Option<SharedString>,
    description: Option<SharedString>,
    above_items: bool,
    mirrored: bool,
) -> Option<Div> {
    if title.is_none() && description.is_none() {
        return None;
    }
    let alone = description.is_none();
    Some(
        div()
            .debug_selector(|| HEADER_SELECTOR.to_owned())
            .flex()
            .flex_col()
            .justify_center()
            .gap(px(look.gap))
            .px(px(look.inset))
            .when(above_items, |this| {
                this.mb(px(if alone { look.space_alone } else { look.space }))
            })
            .when(alone, |this| this.min_h(px(look.height_alone)))
            .when(mirrored, Styled::text_right)
            .children(title.map(|text| line(look.title, text).text_color(look.title_color)))
            .children(
                description
                    .map(|text| line(look.description, text).text_color(look.description_color)),
            ),
    )
}

impl RenderOnce for GroupBox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = group_look(skin, palette(cx));
        look.set_text_size(text_size(skin, look.row.title.size, cx));
        let look = Rc::new(look);
        let mirrored = LayoutDirection::global(cx).is_rtl();
        let count = self.items.len();

        let items = self
            .items
            .into_iter()
            .enumerate()
            .flat_map(|(index, item)| {
                let separator = look.separator.filter(|_| index > 0).map(|(color, inset)| {
                    div()
                        .debug_selector(move || format!("{SEPARATOR_SELECTOR}-{index}"))
                        .flex_none()
                        .h(px(1.))
                        .mx(px(inset))
                        .bg(color)
                        .into_any_element()
                });
                let corners = corners(&look, index, count);
                let item = match item {
                    Item::Row(row) => Placed {
                        row,
                        look: look.clone(),
                        index,
                        corners,
                        mirrored,
                    }
                    .into_any_element(),
                    Item::Content(child) => content(child, &look, index, corners),
                };
                separator.into_iter().chain([item])
            })
            .collect::<Vec<_>>();

        let mut group = div().id(self.id).flex().flex_col().w_full();
        group.style().refine(&self.style);
        group
            .children(header(
                look.header,
                self.title,
                self.description,
                count > 0,
                mirrored,
            ))
            .children((count > 0).then(|| {
                div()
                    .flex()
                    .flex_col()
                    .gap(px(look.spacing))
                    .rounded(px(look.radius))
                    .bg(look.background)
                    .shadow(look.shadows.clone())
                    .children(items)
            }))
    }
}
