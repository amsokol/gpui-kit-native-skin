//! Views of which one is shown, picked by a row of tabs. [`gpui::base::Tabs`] and
//! [`gpui::base::Tab`] behave; this module draws them and the panel.

mod look;
#[cfg(test)]
mod tests;

use std::rc::Rc;

use gpui::base::{Tab as BaseTab, Tabs as BaseTabs};
use gpui::component::{Icon, IconName, Sizable as _};
use gpui::prelude::*;
use gpui::{
    AnyElement, App, Div, ElementId, Role, SharedString, Stateful, StyleRefinement, Window, div, px,
};

use self::look::{PanelFace, TabsLook, tabs_look};
use crate::Skin;
use crate::button::ring_shown;
use crate::draw::{focus_rings, palette};
use crate::skin::text_size;
use crate::toggle_group::{face, pill_line, separator, under_the_pointer};
use crate::tooltip::{Tooltip, TooltipExt as _};

type ClickHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// The debug selectors by which tests find the row, its tabs, followed by their index,
/// the panel and what lies behind it.
const LIST_SELECTOR: &str = "native-skin-tabs";
const TAB_SELECTOR: &str = "native-skin-tab";
const PANEL_SELECTOR: &str = "native-skin-tab-panel";
const BACKDROP_SELECTOR: &str = "native-skin-tab-backdrop";

/// One tab of [`Tabs`]: what names a view in the row.
#[derive(Default)]
pub struct Tab {
    label: Option<SharedString>,
    icon: Option<IconName>,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    tooltip: Option<SharedString>,
}

impl Tab {
    /// A tab with nothing in it yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the text of the tab.
    #[must_use]
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the icon, before the text. A tab with an icon alone needs
    /// [`Tab::accessibility_label`].
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Whether the tab ignores the pointer and the keyboard.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the name a screen reader announces, when the label is not it.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }

    /// Sets the text shown while the pointer rests on the tab.
    #[must_use]
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    fn name(&self) -> Option<SharedString> {
        self.accessibility_label
            .clone()
            .or_else(|| self.label.clone())
    }
}

/// A row of tabs over the panel of the selected one: macOS's tab view, `NavigationView`
/// with its pane on top on Windows, GNOME's inline view switcher. The builder methods
/// have the names of those of GPUI Kit's tab bar.
///
/// The application holds which tab is selected: it gives it with
/// [`Tabs::selected_index`], takes the new one in [`Tabs::on_click`] and gives the
/// content of that one alone with [`Tabs::content`].
///
/// The row is one stop for Tab. The arrow keys, Home and End move between its tabs, and
/// Enter or Space picks the one with focus.
///
/// [`Styled`] methods apply on top of the skin's look of the whole control.
#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    items: Vec<Tab>,
    selected: Option<usize>,
    skin: Option<Skin>,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
    content: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Tabs {
    /// Tabs with this id, empty until they get children.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: None,
            skin: None,
            accessibility_label: None,
            on_click: None,
            content: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Adds a tab.
    #[must_use]
    pub fn child(mut self, tab: impl Into<Tab>) -> Self {
        self.items.push(tab.into());
        self
    }

    /// Adds tabs.
    #[must_use]
    pub fn children(mut self, tabs: impl IntoIterator<Item = impl Into<Tab>>) -> Self {
        self.items.extend(tabs.into_iter().map(Into::into));
        self
    }

    /// Selects the tab at this index, from zero. An index that no tab has selects none.
    #[must_use]
    pub fn selected_index(mut self, index: usize) -> Self {
        self.selected = Some(index);
        self
    }

    /// Calls `handler` with the index of a tab picked by the pointer or the keyboard,
    /// the selected one included.
    #[must_use]
    pub fn on_click(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Adds to the panel under the row, which shows the selected tab's view. Without
    /// content there is no panel.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content.push(content.into_any_element());
        self
    }

    /// Gives these tabs a skin of their own, in place of [`crate::skin`].
    #[must_use]
    pub fn skin(mut self, skin: Skin) -> Self {
        self.skin = Some(skin);
        self
    }

    /// Sets the name a screen reader announces for the row of tabs.
    #[must_use]
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
}

impl Styled for Tabs {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What lies behind the panel, down to the bottom of the control.
fn backdrop(face: PanelFace) -> Div {
    div()
        .debug_selector(|| BACKDROP_SELECTOR.to_owned())
        .absolute()
        .top(px(face.top))
        .bottom_0()
        .left_0()
        .right_0()
        .rounded(px(face.radius))
        .bg(face.background)
        .when_some(face.line, |this, color| {
            this.border_t_1().border_color(color)
        })
}

/// The panel of the selected tab, which a screen reader announces by that tab's name.
fn panel(id: ElementId, name: Option<SharedString>) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(|| PANEL_SELECTOR.to_owned())
        .role(Role::TabPanel)
        .when_some(name, StatefulInteractiveElement::aria_label)
        .relative()
        .flex()
        .flex_col()
        .flex_1()
        .min_h_0()
}

impl RenderOnce for Tabs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let skin = self.skin.unwrap_or_else(|| crate::skin(cx));
        let mut look = tabs_look(skin, palette(cx));
        look.segments.text_size = text_size(skin, look.segments.text_size, cx);
        let look = Rc::new(look);
        let segments = &look.segments;
        let count = self.items.len();
        let selected = self.selected.filter(|&index| index < count);
        let shown = selected.and_then(|index| self.items.get(index));
        let panel_name = shown.and_then(Tab::name);

        let mut list = BaseTabs::new(self.id.clone())
            .debug_selector(|| LIST_SELECTOR.to_owned())
            .flex()
            .flex_shrink_0()
            .items_center()
            .rounded(px(segments.radius))
            .bg(segments.track)
            .px(px(look.inset_x))
            .py(px(look.inset_y));
        if let Some(label) = self.accessibility_label {
            list = list.aria_label(label);
        }
        for (index, tab) in self.items.into_iter().enumerate() {
            if let Some(before) = index.checked_sub(1) {
                let hidden = selected.is_some_and(|at| at == before || at == index);
                list = list.child(separator(segments, segments.separator, hidden, false));
            }
            list = list.child(Item {
                tab,
                look: look.clone(),
                skin,
                index,
                count,
                selected: selected == Some(index),
                on_click: self.on_click.clone(),
            });
        }

        let panel = (!self.content.is_empty()).then(|| {
            panel((self.id, "panel").into(), panel_name)
                .mt(px(look.gap))
                .p(px(look.panel_padding))
                .children(self.content)
        });

        let row = div()
            .relative()
            .flex()
            .flex_shrink_0()
            .when(look.centered, Styled::justify_center)
            .child(list);
        // Positions count from inside this box, whatever padding the application gives
        // the one around it. The backdrop comes first, so that the rest lies on it.
        let body = div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .children(look.face.filter(|_| panel.is_some()).map(backdrop))
            .child(row)
            .children(panel);
        let mut root = div().flex().flex_col().w_full();
        root.style().refine(&self.style);
        root.child(body)
    }
}

/// One tab of the row.
#[derive(IntoElement)]
struct Item {
    tab: Tab,
    look: Rc<TabsLook>,
    skin: Skin,
    index: usize,
    count: usize,
    selected: bool,
    on_click: Option<ClickHandler>,
}

impl RenderOnce for Item {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            tab,
            look,
            skin,
            index,
            count,
            selected,
            on_click,
        } = self;
        let segments = &look.segments;
        let disabled = tab.disabled;
        let id = ElementId::from((TAB_SELECTOR, index));
        // The base tab keeps its focus handle in the state of its id, and takes none.
        // It is rendered below in this element, so both read the same one.
        let focus_handle = window
            .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle().tab_stop(false))
            .read(cx)
            .clone();
        let ring = ring_shown(&focus_handle, disabled, window);
        let states = if selected { segments.on } else { segments.off };
        let paint = if disabled {
            states.disabled
        } else {
            states.rest
        };
        let icon_only = tab.icon.is_some() && tab.label.is_none();
        let name = tab.name();

        let mut item = BaseTab::new(id)
            .selected(selected)
            .disabled(disabled)
            .set_position(index + 1, count);
        if let Some(name) = name {
            item = item.accessibility_label(name);
        }
        if let Some(handler) = on_click {
            item = item.on_click(move |_, window, cx| handler(&index, window, cx));
        }
        let mut item = face(item, segments, paint, icon_only, disabled)
            .debug_selector(move || format!("{TAB_SELECTOR}-{index}"))
            .when(
                selected && !disabled && !segments.shadow.is_empty(),
                |this| this.shadow(segments.shadow.clone()),
            );
        if !disabled {
            item = under_the_pointer(item, states, false);
        }
        if let Some(text) = tab.tooltip {
            item = item.native_tooltip(Tooltip::new(text).skin(skin));
        }

        item.children(
            tab.icon
                .map(|icon| Icon::new(icon).with_size(px(segments.icon_size))),
        )
        .children(tab.label)
        .children(
            segments
                .pill
                .filter(|_| selected)
                .map(|pill| pill_line(pill, disabled)),
        )
        .children(
            ring.then(|| focus_rings(segments.segment_radius, segments.border, segments.focus))
                .into_iter()
                .flatten(),
        )
        .render(window, cx)
    }
}
