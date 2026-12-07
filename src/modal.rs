//! Which windows have a dialog of this library open, for what must keep out of its way.

use std::rc::{Rc, Weak};

use gpui::{App, Global, Window, WindowId};

#[derive(Default)]
struct Modals(Vec<(WindowId, Weak<()>)>);

impl Global for Modals {}

/// Held while a dialog is open. A token, so that a dialog that is no longer drawn, and
/// never closed, goes with its state.
pub(crate) struct Modal {
    _token: Rc<()>,
}

/// Notes that `window` has a dialog open, for as long as what is returned is held.
pub(crate) fn register(window: &Window, cx: &mut App) -> Modal {
    let token = Rc::new(());
    let window = window.window_handle().window_id();
    let modals = &mut cx.default_global::<Modals>().0;
    modals.retain(|(_, held)| held.strong_count() > 0);
    modals.push((window, Rc::downgrade(&token)));
    Modal { _token: token }
}

/// Whether `window` has a dialog open.
pub(crate) fn is_open(window: &Window, cx: &App) -> bool {
    let window = window.window_handle().window_id();
    cx.try_global::<Modals>().is_some_and(|modals| {
        modals
            .0
            .iter()
            .any(|(at, held)| *at == window && held.strong_count() > 0)
    })
}
