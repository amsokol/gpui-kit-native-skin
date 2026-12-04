//! Every control in every skin, side by side: `cargo run --example gallery`.

use gpui::component::{ActiveTheme as _, IconName, Theme, ThemeMode, TitleBar, label::Label};
use gpui::prelude::*;
use gpui::*;
use gpui_kit_native_skin::{Button, Skin};
use gpui_rsx::{rsx, rsx_listener};

/// A stand-in for the system's accent color, which an application reads and puts in
/// the theme.
const ACCENT: u32 = 0x0035_84e4;

struct Gallery {
    clicks: usize,
}

/// Sets the mode, and the accent over the theme's own colors.
fn apply_theme(mode: ThemeMode, window: &mut Window, cx: &mut App) {
    Theme::change(mode, Some(window), cx);
    Theme::update(cx, |theme| {
        theme.primary = rgb(ACCENT).into();
        theme.primary_foreground = gpui::white();
    });
}

fn row(name: &'static str, skin: Skin, cx: &mut Context<Gallery>) -> Div {
    let id = |kind: &str| SharedString::from(format!("{name}-{kind}"));
    rsx! {
        <div class="flex items-center" gap_3>
            <div class="w-24"><Label(name) /></div>
            <Button(id("standard")) skin={skin} label="Button"
                onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                    view.clicks += 1;
                })} />
            <Button(id("primary")) skin={skin} primary label="Primary" />
            <Button(id("icon-label")) skin={skin} icon={IconName::Check} label="With icon" />
            <Button(id("icon")) skin={skin} icon={IconName::Plus}
                accessibility_label="Add" tooltip="Add" />
            <Button(id("disabled")) skin={skin} disabled={true} label="Disabled" />
            <Button(id("disabled-primary")) skin={skin} primary disabled={true}
                label="Disabled" />
        </div>
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let other = if cx.theme().mode.is_dark() {
            ThemeMode::Light
        } else {
            ThemeMode::Dark
        };
        rsx! {
            <div class="size-full flex flex-col">
                <TitleBar::new />
                <div class="flex flex-col p-4" gap_4>
                    {row("macOS", Skin::Mac, cx)}
                    {row("Windows 11", Skin::Windows, cx)}
                    {row("Adwaita", Skin::Adwaita, cx)}
                    <div class="flex items-center" gap_3>
                        <Button("mode") label="Light / dark"
                            onClick={move |_, window, cx| apply_theme(other, window, cx)} />
                        <Label(format!("Clicked {} times", self.clicks)) />
                    </div>
                </div>
            </div>
        }
    }
}

fn main() {
    gpui::application()
        .with_assets(gpui::assets::Assets)
        .run(|cx: &mut App| {
            gpui::init(cx);
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let options = WindowOptions {
                titlebar: Some(TitleBar::title_bar_options()),
                window_decorations: Some(WindowDecorations::Client),
                ..TitleBar::window_options()
            };
            let opened = gpui::open_window(options, cx, |window, cx| {
                let mode = ThemeMode::from(window.appearance());
                apply_theme(mode, window, cx);
                cx.new(|_| Gallery { clicks: 0 })
            });
            if let Err(error) = opened {
                eprintln!("failed to open window: {error:?}");
                std::process::exit(1);
            }
            cx.activate(true);
        });
}
