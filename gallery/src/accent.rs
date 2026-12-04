//! The system's accent color, which the gallery puts in the theme as an application
//! would. The library itself draws with whatever the theme's `primary` is.
//!
//! The color comes from the `mundy` crate: the XDG settings portal on Linux,
//! `UISettings` on Windows and `NSColor.controlAccentColor` on macOS. When the system
//! reports none, the theme keeps its own colors.

use std::time::Duration;

use futures_lite::StreamExt as _;
use gpui::{App, Global, Hsla, rgb};
use mundy::{Interest, Preferences};

/// How long to wait for the system at startup. The window opens afterwards.
const READ_TIMEOUT: Duration = Duration::from_millis(200);

/// Below this contrast ratio against white, text on the accent color turns black.
const MIN_CONTRAST_WITH_WHITE: f64 = 3.0;

/// An sRGB color: red, green and blue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Accent(pub(crate) [u8; 3]);

impl Accent {
    pub(crate) fn color(self) -> Hsla {
        let [red, green, blue] = self.0;
        rgb(u32::from_be_bytes([0, red, green, blue])).into()
    }

    /// White text on the color, or black when the color is too light for white to read.
    pub(crate) fn foreground(self) -> Hsla {
        // WCAG relative luminance.
        let linear = |channel: u8| {
            let value = f64::from(channel) / 255.;
            if value <= 0.040_45 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        let [red, green, blue] = self.0;
        let luminance = 0.2126 * linear(red) + 0.7152 * linear(green) + 0.0722 * linear(blue);
        if 1.05 / (luminance + 0.05) >= MIN_CONTRAST_WITH_WHITE {
            gpui::white()
        } else {
            gpui::black()
        }
    }
}

impl From<mundy::Srgba> for Accent {
    fn from(color: mundy::Srgba) -> Self {
        let [red, green, blue, _] = color.to_u8_array();
        Self([red, green, blue])
    }
}

/// The accent color last reported by the system.
#[derive(Default)]
struct SystemAccent(Option<Accent>);

impl Global for SystemAccent {}

pub(crate) fn current(cx: &App) -> Option<Accent> {
    cx.try_global::<SystemAccent>().and_then(|accent| accent.0)
}

pub(crate) fn set(cx: &mut App, accent: Option<Accent>) {
    cx.set_global(SystemAccent(accent));
}

/// Reads the accent color once. Call before opening the window, on the main thread.
pub(crate) fn init(cx: &mut App) {
    let accent = Preferences::once_blocking(Interest::AccentColor, READ_TIMEOUT)
        .and_then(|preferences| preferences.accent_color.0)
        .map(Accent::from);
    set(cx, accent);
}

/// Follows accent color changes and calls `on_change` after each one.
pub(crate) fn watch(cx: &mut App, on_change: impl Fn(&mut App) + 'static) {
    cx.spawn(async move |cx| {
        let mut stream = Preferences::stream(Interest::AccentColor);
        while let Some(preferences) = stream.next().await {
            let accent = preferences.accent_color.0.map(Accent::from);
            cx.update(|cx| {
                if current(cx) != accent {
                    set(cx, accent);
                    on_change(cx);
                }
            });
        }
    })
    .detach();
}
