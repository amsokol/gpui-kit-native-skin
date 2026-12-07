//! How each system writes the keys of a command beside it.

use gpui::{KeybindingKeystroke, Modifiers};

use crate::Skin;

/// The keys of a binding, as `skin` writes them. The keys of a chord stand apart.
pub(crate) fn written(skin: Skin, strokes: &[KeybindingKeystroke]) -> String {
    strokes
        .iter()
        .map(|stroke| stroke_written(skin, *stroke.modifiers(), stroke.key()))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The keys of a binding as ARIA names them, which is one way in every system.
pub(crate) fn aria(strokes: &[KeybindingKeystroke]) -> String {
    strokes
        .iter()
        .map(|stroke| {
            let held = stroke.modifiers();
            let key = match stroke.key() {
                "pageup" => "PageUp".to_owned(),
                "pagedown" => "PageDown".to_owned(),
                "left" => "ArrowLeft".to_owned(),
                "right" => "ArrowRight".to_owned(),
                "up" => "ArrowUp".to_owned(),
                "down" => "ArrowDown".to_owned(),
                key => named(key, "Escape"),
            };
            joined(
                [
                    (held.control, "Control"),
                    (held.alt, "Alt"),
                    (held.shift, "Shift"),
                    (held.platform, "Meta"),
                ],
                &key,
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn stroke_written(skin: Skin, held: Modifiers, key: &str) -> String {
    match skin {
        #[cfg(feature = "macos")]
        Skin::Mac => mac(held, key),
        #[cfg(feature = "windows")]
        Skin::Windows => joined(
            [
                (held.platform, "Win"),
                (held.control, "Ctrl"),
                (held.alt, "Alt"),
                (held.shift, "Shift"),
            ],
            &named(key, "Esc"),
        ),
        // The order of GTK's `gtk_accelerator_get_label`.
        #[cfg(feature = "adwaita")]
        Skin::Adwaita => joined(
            [
                (held.shift, "Shift"),
                (held.control, "Ctrl"),
                (held.alt, "Alt"),
                (held.platform, "Super"),
            ],
            &named(key, "Escape"),
        ),
    }
}

/// The signs of the Mac, in the order of Apple's UI kit, with nothing between them.
#[cfg(feature = "macos")]
fn mac(held: Modifiers, key: &str) -> String {
    let mut text: String = [
        (held.control, '⌃'),
        (held.alt, '⌥'),
        (held.shift, '⇧'),
        (held.platform, '⌘'),
    ]
    .into_iter()
    .filter_map(|(down, sign)| down.then_some(sign))
    .collect();
    let sign = match key {
        "enter" => "↩",
        "escape" => "⎋",
        "backspace" => "⌫",
        "delete" => "⌦",
        "tab" => "⇥",
        "left" => "←",
        "right" => "→",
        "up" => "↑",
        "down" => "↓",
        "home" => "↖",
        "end" => "↘",
        "pageup" => "⇞",
        "pagedown" => "⇟",
        _ => "",
    };
    if sign.is_empty() {
        text.push_str(&named(key, "⎋"));
    } else {
        text.push_str(sign);
    }
    text
}

/// A key's name: a letter or a function key in capitals, a word with its first.
fn named(key: &str, escape: &str) -> String {
    match key {
        "escape" => escape.to_owned(),
        "pageup" => "Page Up".to_owned(),
        "pagedown" => "Page Down".to_owned(),
        _ => {
            let mut letters = key.chars();
            letters.next().map_or_else(String::new, |first| {
                let mut name: String = first.to_uppercase().collect();
                name.push_str(letters.as_str());
                name
            })
        }
    }
}

fn joined(held: [(bool, &str); 4], key: &str) -> String {
    held.into_iter()
        .filter_map(|(down, name)| down.then_some(name))
        .chain([key])
        .collect::<Vec<_>>()
        .join("+")
}

#[cfg(test)]
mod tests {
    use gpui::{KeybindingKeystroke, Keystroke};

    use super::{aria, written};
    use crate::Skin;

    fn strokes(keys: &'static str) -> Vec<KeybindingKeystroke> {
        keys.split(' ')
            .map(|key| KeybindingKeystroke::from_keystroke(Keystroke::parse(key).unwrap()))
            .collect()
    }

    #[test]
    fn a_screen_reader_gets_arias_names() {
        for (keys, named) in [
            ("ctrl-alt-shift-cmd-k", "Control+Alt+Shift+Meta+K"),
            ("alt-pageup", "Alt+PageUp"),
            ("shift-left", "Shift+ArrowLeft"),
            ("ctrl-k ctrl-o", "Control+K Control+O"),
        ] {
            assert_eq!(aria(&strokes(keys)), named, "{keys}");
        }
    }

    #[test]
    fn each_system_writes_keys_its_way() {
        for (keys, mac, windows, gnome) in [
            ("ctrl-c", "⌃C", "Ctrl+C", "Ctrl+C"),
            ("ctrl-shift-s", "⌃⇧S", "Ctrl+Shift+S", "Shift+Ctrl+S"),
            (
                "ctrl-alt-shift-cmd-k",
                "⌃⌥⇧⌘K",
                "Win+Ctrl+Alt+Shift+K",
                "Shift+Ctrl+Alt+Super+K",
            ),
            ("f10", "F10", "F10", "F10"),
            ("delete", "⌦", "Delete", "Delete"),
            ("escape", "⎋", "Esc", "Escape"),
            ("alt-pageup", "⌥⇞", "Alt+Page Up", "Alt+Page Up"),
            ("ctrl-k ctrl-o", "⌃K ⌃O", "Ctrl+K Ctrl+O", "Ctrl+K Ctrl+O"),
        ] {
            let strokes = strokes(keys);
            assert_eq!(written(Skin::Mac, &strokes), mac, "{keys}");
            assert_eq!(written(Skin::Windows, &strokes), windows, "{keys}");
            assert_eq!(written(Skin::Adwaita, &strokes), gnome, "{keys}");
        }
    }
}
