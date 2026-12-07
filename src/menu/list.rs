//! A list of options in the panel of a menu: that of a select, searchable or not, and of
//! a combobox. Whose it is opens and closes it, and says which option is highlighted.
//!
//! GPUI Kit's `base` leaves to the application how typed text picks options. That is
//! here too: [`containing`], [`starting`] and [`exact`], which ignore the case.

use std::rc::Rc;

use gpui::base::Scrollbar;
use gpui::component::{Icon, IconName, Sizable as _};
use gpui::prelude::*;
use gpui::{App, Div, Role, ScrollHandle, SharedString, Stateful, Window, div, px};

use super::look::{Mark, MenuLook};
use super::row;
use crate::scroll;
use crate::scroll::look::ScrollbarLook;

/// How tests find the options.
pub(crate) const OPTION_SELECTOR: &str = "native-skin-option";

/// What happens to the option at this position among all of them.
pub(crate) type OnOption = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// How a list scrolls once it is too tall.
pub(crate) struct Scrolling {
    pub(crate) handle: ScrollHandle,
    /// The most that the rows take.
    pub(crate) height: f32,
    pub(crate) bar: ScrollbarLook,
}

/// The rows of a list, about to be drawn. Options are counted among all of them, shown
/// or not.
pub(crate) struct OptionList<'a> {
    pub(crate) menu: &'a MenuLook,
    pub(crate) labels: &'a [SharedString],
    /// The options in view, in order.
    pub(crate) shown: &'a [usize],
    pub(crate) chosen: Option<usize>,
    pub(crate) highlighted: Option<usize>,
    pub(crate) on_hover: OnOption,
    pub(crate) on_choose: OnOption,
}

impl OptionList<'_> {
    /// Puts the rows in `panel`, after what it holds. With `scrolling` the rows scroll,
    /// and [`ScrollHandle::scroll_to_item`] counts them among the shown.
    pub(crate) fn fill(&self, panel: Stateful<Div>, scrolling: Option<Scrolling>) -> Stateful<Div> {
        let rows = self.shown.iter().filter_map(|&index| {
            self.labels
                .get(index)
                .map(|label| self.row(index, label.clone()))
        });
        let Some(Scrolling {
            handle,
            height,
            bar,
        }) = scrolling
        else {
            return panel.children(rows);
        };
        let viewport = div()
            .id("options")
            .flex()
            .flex_col()
            .gap(px(self.menu.row_spacing))
            .max_h(px(height))
            .overflow_y_scroll()
            .track_scroll(&handle)
            .children(rows);
        let scrollbar = div()
            .absolute()
            .top_0()
            .right_0()
            .bottom_0()
            .left_0()
            .child(
                Scrollbar::vertical(&handle)
                    .id("scrollbar")
                    .styles(|styles| scroll::styled(styles, bar)),
            );
        panel.child(
            div()
                .relative()
                .flex()
                .flex_col()
                .child(viewport)
                .child(scrollbar),
        )
    }

    fn row(&self, index: usize, label: SharedString) -> Stateful<Div> {
        let menu = self.menu;
        let chosen = self.chosen == Some(index);
        let highlighted = self.highlighted == Some(index);
        let paint = match (chosen, highlighted) {
            (false, false) => menu.row,
            (true, false) => menu.chosen,
            (false, true) => menu.highlighted,
            (true, true) => menu.chosen_highlighted,
        };
        let check = || {
            // A slot of a fixed width, so that the labels line up.
            div().flex_none().w(px(14.)).when(chosen, |this| {
                this.child(Icon::new(IconName::Check).with_size(px(14.)))
            })
        };
        let on_hover = self.on_hover.clone();
        let on_choose = self.on_choose.clone();

        row(("option", index), menu, paint)
            .debug_selector(|| format!("{OPTION_SELECTOR}-{index}"))
            .role(Role::ListBoxOption)
            .aria_label(label.clone())
            .aria_selected(chosen)
            .when(
                highlighted,
                StatefulInteractiveElement::aria_active_descendant,
            )
            .on_hover(move |hovered, window, cx| {
                if *hovered {
                    on_hover(index, window, cx);
                }
            })
            .on_click(move |_, window, cx| on_choose(index, window, cx))
            .when(menu.mark == Mark::CheckBefore, |this| this.child(check()))
            .child(div().flex_1().child(label))
            .when(menu.mark == Mark::CheckAfter, |this| this.child(check()))
            .when_some(
                match menu.mark {
                    Mark::Pill(color) if chosen => Some(color),
                    _ => None,
                },
                |this, color| {
                    this.child(
                        div()
                            .absolute()
                            .left(px(1.))
                            .top(px((menu.row_height - 16.) / 2.))
                            .w(px(3.))
                            .h(px(16.))
                            .rounded(px(1.5))
                            .bg(color),
                    )
                },
            )
    }
}

/// The options that have `text` in them: all of them for an empty one.
pub(crate) fn containing(labels: &[SharedString], text: &str) -> Vec<usize> {
    let text = text.to_lowercase();
    labels
        .iter()
        .enumerate()
        .filter(|(_, label)| label.to_lowercase().contains(&text))
        .map(|(index, _)| index)
        .collect()
}

/// The first option that begins with `text`, which is not empty.
pub(crate) fn starting(labels: &[SharedString], text: &str) -> Option<usize> {
    let text = text.to_lowercase();
    (!text.is_empty())
        .then(|| {
            labels
                .iter()
                .position(|label| label.to_lowercase().starts_with(&text))
        })
        .flatten()
}

/// The first option that is `text`.
pub(crate) fn exact(labels: &[SharedString], text: &str) -> Option<usize> {
    let text = text.to_lowercase();
    labels.iter().position(|label| label.to_lowercase() == text)
}

/// The option that the keyboard goes to from `from`, among those `shown`: the next one,
/// or the one before. It stops at the ends. With none highlighted, it starts at the
/// first going down and at the last going up.
pub(crate) fn step(shown: &[usize], from: Option<usize>, down: bool) -> Option<usize> {
    let at = from.and_then(|from| shown.iter().position(|&index| index == from));
    let next = match at {
        None if down => 0,
        None => shown.len().saturating_sub(1),
        Some(at) if down => at.saturating_add(1).min(shown.len().saturating_sub(1)),
        Some(at) => at.saturating_sub(1),
    };
    shown.get(next).copied()
}

#[cfg(test)]
mod tests {
    use gpui::SharedString;

    use super::{containing, exact, starting, step};

    fn labels() -> Vec<SharedString> {
        ["Arial", "Courier", "Garamond", "Courier New"]
            .into_iter()
            .map(SharedString::from)
            .collect()
    }

    #[test]
    fn text_picks_the_options_that_have_it_in_any_case() {
        let labels = labels();
        assert_eq!(containing(&labels, ""), [0, 1, 2, 3]);
        assert_eq!(containing(&labels, "AR"), [0, 2]);
        assert_eq!(containing(&labels, "new"), [3]);
        assert_eq!(containing(&labels, "mono"), [] as [usize; 0]);
    }

    #[test]
    fn the_start_of_text_picks_the_first_option_that_begins_with_it() {
        let labels = labels();
        assert_eq!(starting(&labels, "cour"), Some(1));
        assert_eq!(starting(&labels, "courier n"), Some(3));
        assert_eq!(starting(&labels, "rial"), None);
        assert_eq!(starting(&labels, ""), None);
        assert_eq!(exact(&labels, "courier"), Some(1));
        assert_eq!(exact(&labels, "cour"), None);
    }

    #[test]
    fn the_keyboard_walks_the_shown_options_and_stops_at_the_ends() {
        let shown = [1, 3, 4];
        assert_eq!(step(&shown, None, true), Some(1));
        assert_eq!(step(&shown, None, false), Some(4));
        assert_eq!(step(&shown, Some(1), true), Some(3));
        assert_eq!(step(&shown, Some(4), true), Some(4));
        assert_eq!(step(&shown, Some(1), false), Some(1));
        // One that is not shown counts as none.
        assert_eq!(step(&shown, Some(2), true), Some(1));
        assert_eq!(step(&[], Some(1), true), None);
    }
}
