//! The font the desktop uses for its interface, which the gallery puts in the theme as
//! an application would.
//!
//! GPUI picks the system's font itself on macOS and Windows. On Linux it takes a fixed
//! family, so the desktop's own setting is read here, through the XDG settings portal:
//! the family, and the size for the GNOME skin.

use std::{env, time::Duration};

use futures_lite::{FutureExt as _, StreamExt as _, stream};
use gpui::{App, AsyncApp, Global, Pixels, SharedString, px};

/// The family GPUI resolves by itself, used when the system names none that is installed.
const DEFAULT_FAMILY: &str = ".SystemUIFont";

/// How long to wait for the system at startup. The window opens afterwards.
const READ_TIMEOUT: Duration = Duration::from_millis(200);

/// A desktop gives sizes in points, of which 72 make an inch of 96 pixels.
const PIXELS_PER_POINT: f32 = 96. / 72.;

/// The words that may follow the family in a GNOME (Pango) font description, in lower case.
const STYLE_WORDS: &[&str] = &[
    "thin",
    "ultra-light",
    "extra-light",
    "light",
    "semi-light",
    "demi-light",
    "book",
    "regular",
    "medium",
    "semi-bold",
    "demi-bold",
    "bold",
    "ultra-bold",
    "extra-bold",
    "heavy",
    "black",
    "ultra-black",
    "extra-black",
    "normal",
    "roman",
    "italic",
    "oblique",
    "small-caps",
    "ultra-condensed",
    "extra-condensed",
    "condensed",
    "semi-condensed",
    "semi-expanded",
    "expanded",
    "extra-expanded",
    "ultra-expanded",
];

/// What a desktop's font setting says.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Description {
    /// The families the value may stand for, the most likely first.
    pub(crate) families: Vec<String>,
    pub(crate) size: Option<Pixels>,
}

/// Where a desktop keeps its UI font, and how it writes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Source {
    /// GNOME, and the desktops built on its settings: `Ubuntu Sans Bold 10`.
    Gnome,
    /// KDE Plasma: `Noto Sans,10,-1,5,50,0,0,0,0,0`.
    Kde,
}

impl Source {
    /// The order to ask in. KDE may also answer for GNOME's key, with a default that is
    /// not the user's choice, so on KDE its own key comes first.
    fn in_order(desktop: &str) -> [Self; 2] {
        if desktop.split(':').any(|name| name == "KDE") {
            [Self::Kde, Self::Gnome]
        } else {
            [Self::Gnome, Self::Kde]
        }
    }

    /// The namespace and the key in the settings portal.
    fn setting(self) -> (&'static str, &'static str) {
        match self {
            Self::Gnome => ("org.gnome.desktop.interface", "font-name"),
            Self::Kde => ("org.kde.kdeglobals.General", "font"),
        }
    }

    fn describe(self, value: &str) -> Description {
        match self {
            Self::Gnome => gnome(value),
            Self::Kde => kde(value),
        }
    }
}

/// A size in points as pixels, if it is a size at all.
fn points(text: &str) -> Option<Pixels> {
    let value = text.parse::<f32>().ok().filter(|value| *value > 0.)?;
    Some(px(value * PIXELS_PER_POINT))
}

/// A Pango description is `family [style words] [size]`, the size in points or, with
/// `px`, in pixels. A family may itself end in a style word ("Arial Black"), so every
/// reading is returned, the longest family first, to take the first one installed.
fn gnome(value: &str) -> Description {
    // Variations such as `@wght=500` follow the size.
    let mut words: Vec<&str> = value
        .split_whitespace()
        .filter(|word| !word.starts_with('@'))
        .collect();
    let size = words.last().and_then(|word| match word.strip_suffix("px") {
        Some(pixels) => pixels.parse::<f32>().ok().map(px),
        None => points(word),
    });
    if size.is_some() {
        words.pop();
    }

    let mut families = Vec::new();
    while !words.is_empty() {
        families.push(words.join(" ").trim_end_matches(',').to_owned());
        let ends_in_style = words.last().is_some_and(|word| {
            STYLE_WORDS.contains(&word.trim_end_matches(',').to_ascii_lowercase().as_str())
        });
        if !ends_in_style {
            break;
        }
        words.pop();
    }
    Description { families, size }
}

/// KDE writes the family first, then the size in points (-1 when it is set in pixels,
/// which come next).
fn kde(value: &str) -> Description {
    let mut fields = value.split(',').map(str::trim);
    let families = fields
        .next()
        .filter(|family| !family.is_empty())
        .map(str::to_owned)
        .into_iter()
        .collect();
    let in_points = fields.next().and_then(points);
    let in_pixels = fields
        .next()
        .and_then(|text| text.parse::<f32>().ok())
        .filter(|value| *value > 0.)
        .map(px);
    Description {
        families,
        size: in_points.or(in_pixels),
    }
}

/// The installed family the system asked for.
#[derive(Default)]
struct SystemFont(Option<SharedString>);

impl Global for SystemFont {}

/// The family the theme should use.
pub(crate) fn family(cx: &App) -> SharedString {
    cx.try_global::<SystemFont>()
        .and_then(|font| font.0.clone())
        .unwrap_or_else(|| DEFAULT_FAMILY.into())
}

/// Keeps the first installed family of `font` for [`family`], and gives the controls its
/// size.
pub(crate) fn set(cx: &mut App, font: &Description) {
    let installed = if font.families.is_empty() {
        Vec::new()
    } else {
        cx.text_system().all_font_names()
    };
    let found = font
        .families
        .iter()
        .find(|family| installed.contains(family))
        .map(|family| SharedString::from(family.clone()));
    cx.set_global(SystemFont(found));
    gpui_kit_native_skin::set_adwaita_text_size(cx, font.size);
}

fn sources() -> [Source; 2] {
    Source::in_order(&env::var("XDG_CURRENT_DESKTOP").unwrap_or_default())
}

/// The first source that has a value, with that value.
async fn first_setting() -> Option<(Source, String)> {
    for source in sources() {
        let (namespace, key) = source.setting();
        if let Some(value) = portal::read(namespace, key).await {
            return Some((source, value));
        }
    }
    None
}

/// Reads the font the system asks for, to pass to [`set`]. Empty when GPUI's own choice
/// is right (macOS, Windows) or the system does not answer in time.
pub(crate) async fn read(cx: &mut AsyncApp) -> Description {
    let timer = cx.background_executor().timer(READ_TIMEOUT);
    let timeout = async {
        timer.await;
        None
    };
    first_setting()
        .or(timeout)
        .await
        .map_or_default(|(source, value)| source.describe(&value))
}

/// Follows the font in the system settings and calls `on_change` after each value, the
/// first included: [`read`] may have given up before it arrived.
pub(crate) fn watch(cx: &mut App, on_change: impl Fn(&mut App) + 'static) {
    cx.spawn(async move |cx| {
        let Some((source, _)) = first_setting().await else {
            return;
        };
        let (namespace, key) = source.setting();
        // Subscribe before reading, so that no change gets lost between the two.
        let Some(changes) = portal::changes(namespace, key).await else {
            return;
        };
        let current = portal::read(namespace, key).await;
        let mut values = stream::iter(current).chain(changes);
        while let Some(value) = values.next().await {
            let font = source.describe(&value);
            cx.update(|cx| {
                set(cx, &font);
                on_change(cx);
            });
        }
    })
    .detach();
}

/// The XDG settings portal. This is the only code that exists on Linux alone: `ashpd`
/// is a Linux dependency.
#[cfg(target_os = "linux")]
mod portal {
    use ashpd::desktop::settings::Settings;
    use futures_lite::{StreamExt as _, stream};

    /// A setting's text value, or `None` when there is no portal or no such setting.
    pub(super) async fn read(namespace: &str, key: &str) -> Option<String> {
        let settings = Settings::new().await.ok()?;
        settings.read::<String>(namespace, key).await.ok()
    }

    /// The values a setting takes from now on.
    pub(super) async fn changes(namespace: &str, key: &str) -> Option<stream::Boxed<String>> {
        let settings = Settings::new().await.ok()?;
        let values = settings
            .receive_setting_changed_with_args::<String>(namespace, key)
            .await
            .ok()?;
        Some(values.filter_map(Result::ok).boxed())
    }
}

/// Other systems have no portal, and GPUI already picks their UI font.
#[cfg(not(target_os = "linux"))]
mod portal {
    use futures_lite::stream;

    pub(super) async fn read(_namespace: &str, _key: &str) -> Option<String> {
        std::future::ready(None).await
    }

    pub(super) async fn changes(_namespace: &str, _key: &str) -> Option<stream::Boxed<String>> {
        std::future::ready(None).await
    }
}

#[cfg(test)]
mod tests {
    use gpui::px;

    use super::{Description, Source, gnome, kde};

    fn font(families: &[&str], size: Option<f32>) -> Description {
        Description {
            families: families.iter().map(|&name| name.to_owned()).collect(),
            size: size.map(px),
        }
    }

    #[test]
    fn reads_a_gnome_font() {
        assert_eq!(gnome("Open Sans 10.5"), font(&["Open Sans"], Some(14.)));
        assert_eq!(gnome("Inter 14px @wght=500"), font(&["Inter"], Some(14.)));
        assert_eq!(gnome("Cantarell"), font(&["Cantarell"], None));
        assert_eq!(gnome(""), font(&[], None));
        assert_eq!(
            gnome("Arial Black 12"),
            font(&["Arial Black", "Arial"], Some(16.))
        );
    }

    #[test]
    fn reads_a_kde_font() {
        assert_eq!(
            kde("Noto Sans,12,-1,5,50,0,0,0,0,0"),
            font(&["Noto Sans"], Some(16.))
        );
        assert_eq!(
            kde("Noto Sans,-1,15,5,50,0,0,0,0,0"),
            font(&["Noto Sans"], Some(15.))
        );
        assert_eq!(kde(""), font(&[], None));
    }

    #[test]
    fn kde_asks_its_own_key_first() {
        assert_eq!(Source::in_order("KDE"), [Source::Kde, Source::Gnome]);
        assert_eq!(
            Source::in_order("ubuntu:GNOME"),
            [Source::Gnome, Source::Kde]
        );
    }
}
