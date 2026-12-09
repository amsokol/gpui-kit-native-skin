//! Every control of the library, each on a page chosen in the sidebar, in the platform and
//! the theme chosen in the title bar: `cargo run -p gallery`.

// Tests may panic. clippy.toml covers `unwrap`, `expect`, `panic!` and indexing;
// the rest of the no-panic lints (Cargo.toml) are allowed here, in test builds only.
#![cfg_attr(
    test,
    allow(
        clippy::disallowed_macros,
        clippy::string_slice,
        clippy::todo,
        clippy::unimplemented,
        clippy::unreachable,
        reason = "tests may panic"
    )
)]

mod accent;
mod system_font;
#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use gpui::base::input::{InputState, TextareaState};
use gpui::component::{
    ActiveTheme as _, IconName, Theme, ThemeMode, TitleBar, label::Label, window_corner_radii,
};
use gpui::prelude::*;
use gpui::*;
use gpui_kit_native_skin::{
    AlertDialog, AppMenuBar, Breadcrumb, BreadcrumbItem, Button, Checkbox, Collapsible, Combobox,
    ComboboxMatching, ContextMenu, Dialog, DialogAction, DialogClose, GroupBox, GroupRow, Input,
    Link, ListBox, ListRow, MenuButton, NumberInput, Popover, PopupMenu, PopupMenuItem, Progress,
    Radio, RadioGroup, Select, Sidebar, Skin, Slider, Spinner, Switch, Tab, Tabs, Textarea, Toggle,
    ToggleGroup, Tooltip, TooltipExt as _, set_skin, skin,
};
use gpui_rsx::{rsx, rsx_listener};
use mimalloc::MiMalloc;

/// Microsoft's mimalloc, for the whole application.
#[global_allocator]
static ALLOCATOR: MiMalloc = MiMalloc;

/// Room for the controls of every skin, the tallest being 34 px.
const TITLE_BAR_HEIGHT: f32 = 48.;

/// On Linux the system's light or dark mode arrives shortly after startup, and GPUI
/// reports "light" until then. Wait up to this long for "dark" before opening the window.
const APPEARANCE_WAIT: Duration = Duration::from_millis(100);
const APPEARANCE_POLL: Duration = Duration::from_millis(5);

const SIDEBAR_WIDTH: f32 = 200.;

/// The corner radius of the window where it draws its own frame (on Linux): that of
/// GNOME's, libadwaita's `--window-radius` of 15 px. Elsewhere the system draws the corners.
const WINDOW_RADIUS: Pixels = px(15.);

/// The path of the Breadcrumb page, from its root.
const FOLDERS: [&str; 3] = ["Home", "Documents", "Reports"];

actions!(
    gallery,
    [
        /// The commands of the File menu of the Menu page, which have keys.
        NewWindow,
        /// Opens a file: the Open… command of that menu.
        OpenFile,
        /// Saves: the Save command of that menu.
        SaveFile,
        /// Closes the gallery: the application's menu.
        Quit,
        /// Takes the light theme: the application's menu.
        LightTheme,
        /// Takes the dark theme: the application's menu.
        DarkTheme
    ]
);

/// The ways the View menu of the Menu page sorts by.
const SORTS: [&str; 3] = ["Name", "Date", "Size"];

const PAGES: [(Page, &str); 25] = [
    (Page::Breadcrumb, "Breadcrumb"),
    (Page::Button, "Button"),
    (Page::Checkbox, "Checkbox"),
    (Page::Collapsible, "Collapsible"),
    (Page::Combobox, "Combobox"),
    (Page::Dialog, "Dialog"),
    (Page::GroupBox, "GroupBox"),
    (Page::Input, "Input"),
    (Page::Link, "Link"),
    (Page::ListBox, "ListBox"),
    (Page::Menu, "Menu"),
    (Page::NumberInput, "NumberInput"),
    (Page::Popover, "Popover"),
    (Page::Progress, "Progress"),
    (Page::Radio, "Radio"),
    (Page::Select, "Select"),
    (Page::Sidebar, "Sidebar"),
    (Page::Slider, "Slider"),
    (Page::Spinner, "Spinner"),
    (Page::Switch, "Switch"),
    (Page::Tabs, "Tabs"),
    (Page::Textarea, "Textarea"),
    (Page::Toggle, "Toggle"),
    (Page::ToggleGroup, "ToggleGroup"),
    (Page::Tooltip, "Tooltip"),
];

/// What the combo boxes offer, more than a list shows at once.
const FONTS: [&str; 18] = [
    "Arial",
    "Avenir",
    "Baskerville",
    "Cantarell",
    "Courier New",
    "DejaVu Sans",
    "Futura",
    "Garamond",
    "Georgia",
    "Helvetica",
    "Inter",
    "Liberation Mono",
    "Noto Serif",
    "Palatino",
    "Segoe UI",
    "Times New Roman",
    "Ubuntu",
    "Verdana",
];

/// What the select with a search chooses from.
const COUNTRIES: [&str; 30] = [
    "Argentina",
    "Australia",
    "Austria",
    "Belgium",
    "Brazil",
    "Canada",
    "Chile",
    "Denmark",
    "Egypt",
    "Finland",
    "France",
    "Germany",
    "Greece",
    "Iceland",
    "India",
    "Ireland",
    "Italy",
    "Japan",
    "Kenya",
    "Mexico",
    "Netherlands",
    "New Zealand",
    "Norway",
    "Poland",
    "Portugal",
    "Spain",
    "Sweden",
    "Switzerland",
    "United Kingdom",
    "United States",
];

const FRUITS: [(Fruit, &str); 3] = [
    (Fruit::Apple, "Apple"),
    (Fruit::Banana, "Banana"),
    (Fruit::Cherry, "Cherry"),
];

/// Something to choose in the select of the page.
#[derive(Clone, Copy, PartialEq)]
enum Fruit {
    Apple,
    Banana,
    Cherry,
}

/// What the toggles of the Toggle page hold.
#[derive(Debug, Clone, Copy)]
struct Toggles {
    bold: bool,
    italic: bool,
    starred: bool,
}

/// What was last done by the menus of the Menu page, and what their checks show.
#[derive(Debug, Clone, Copy)]
struct Menus {
    last: &'static str,
    /// Which of [`SORTS`].
    sort: usize,
    hidden: bool,
}

/// What is on in the groups of the `ToggleGroup` page.
#[derive(Debug, Clone, Copy)]
struct Groups {
    side: [bool; 3],
    marks: [bool; 3],
    days: [bool; 3],
}

/// The values of the check boxes.
#[derive(Clone, Copy)]
struct Checks {
    terms: bool,
    /// Under "Sync everything", as is `calendar`.
    mail: bool,
    calendar: bool,
}

/// The text of the fields of the Combobox, Input, `NumberInput` and Textarea pages.
#[derive(Clone)]
struct Fields {
    name: Entity<InputState>,
    city: Entity<InputState>,
    password: Entity<InputState>,
    disabled: Entity<InputState>,
    notes: Entity<TextareaState>,
    grows: Entity<TextareaState>,
    locked: Entity<TextareaState>,
    count: Entity<InputState>,
    ratio: Entity<InputState>,
    typed: Entity<InputState>,
    fixed: Entity<InputState>,
    /// The field of the dialog on the Dialog page.
    rename: Entity<InputState>,
    /// The combo box that narrows its list, the one that highlights in it and a
    /// disabled one.
    filtered: Entity<InputState>,
    highlighted: Entity<InputState>,
    unused: Entity<InputState>,
}

impl Fields {
    fn new(window: &mut Window, cx: &mut App) -> Self {
        let mut field =
            |build: fn(InputState) -> InputState| cx.new(|cx| build(InputState::new(window, cx)));
        let name = field(|state| state.placeholder("Name"));
        let city = field(|state| state.default_value("Lisbon"));
        let password = field(|state| state.masked(true).default_value("secret"));
        let disabled = field(|state| state.default_value("Disabled"));
        let count = field(|state| state.default_value("1").min(0.).max(10.));
        let ratio = field(|state| state.default_value("0.5").step(0.1).min(0.).max(1.));
        let typed = field(|state| state.placeholder("Year"));
        let fixed = field(|state| state.default_value("42"));
        let rename = field(|state| state.default_value("Report.txt"));
        let filtered = field(|state| state.placeholder("Font, filtered"));
        let highlighted = field(|state| state.placeholder("Font, highlighted"));
        let unused = field(|state| state.default_value("Disabled"));
        let mut area = |build: fn(TextareaState) -> TextareaState| {
            cx.new(|cx| build(TextareaState::new(window, cx)))
        };
        Self {
            name,
            city,
            password,
            disabled,
            count,
            ratio,
            typed,
            fixed,
            rename,
            filtered,
            highlighted,
            unused,
            notes: area(|state| {
                state.rows(4).default_value(
                    "Notes wrap at the words.\nScroll to see the rest of them.\n\
                     The third line.\nThe fourth.\nThe fifth.\nThe last.",
                )
            }),
            grows: area(|state| state.auto_grow(2, 4).placeholder("Grows with its text")),
            locked: area(|state| state.rows(2).default_value("Disabled")),
        }
    }
}

/// A control with a page of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Breadcrumb,
    Button,
    Checkbox,
    Collapsible,
    Combobox,
    Dialog,
    GroupBox,
    Input,
    Link,
    ListBox,
    Menu,
    NumberInput,
    Popover,
    Progress,
    Radio,
    Select,
    Sidebar,
    Slider,
    Spinner,
    Switch,
    Tabs,
    Textarea,
    Toggle,
    ToggleGroup,
    Tooltip,
}

struct Gallery {
    page: Page,
    clicks: usize,
    /// How often the counting link of the Link page was followed.
    followed: usize,
    /// How often the rows of the `GroupBox` page that open something were pressed.
    opened: usize,
    /// Which of [`PLACES`] the list of the `ListBox` page has chosen.
    place: usize,
    fruit: Fruit,
    /// Which of [`COUNTRIES`] the Combobox page's select has.
    country: usize,
    /// What is chosen in the sidebar that the Sidebar page shows.
    sample: Fruit,
    /// Whether the switches of the Switch page are on.
    wifi: bool,
    quiet: bool,
    /// What is on, on the Toggle page.
    toggles: Toggles,
    /// What is on, on the `ToggleGroup` page.
    groups: Groups,
    /// What the menus of the Menu page hold.
    menus: Menus,
    /// Which sections of the Collapsible page are open.
    sections: [bool; 2],
    /// How the last dialog of the Dialog page was answered.
    answer: &'static str,
    /// The selected tab of each of the two rows of the Tabs page.
    tabs: [usize; 2],
    /// What is checked on the Checkbox page.
    checks: Checks,
    /// What the groups of the Radio page have chosen, the one in a column and in a row.
    size: usize,
    align: usize,
    /// Where the sliders of the Slider page stand, the one in steps of 1 and of 10.
    volume: f32,
    brightness: f32,
    /// How much the first bar of the Progress page shows, in percent.
    done: f32,
    /// How many [`FOLDERS`] the path of the Breadcrumb page shows.
    depth: usize,
    /// The fields of the Input page.
    fields: Fields,
}

impl Gallery {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.set_menus(app_menus(cx.theme().mode));
        Self {
            page: Page::Button,
            clicks: 0,
            followed: 0,
            opened: 0,
            place: 0,
            fruit: Fruit::Apple,
            country: 0,
            sample: Fruit::Apple,
            wifi: true,
            quiet: false,
            toggles: Toggles {
                bold: true,
                italic: false,
                starred: false,
            },
            groups: Groups {
                side: [true, false, false],
                marks: [false, true, false],
                days: [true, false, true],
            },
            menus: Menus {
                last: "none yet",
                sort: 0,
                hidden: false,
            },
            sections: [true, false],
            answer: "not yet",
            tabs: [0, 0],
            checks: Checks {
                terms: false,
                mail: true,
                calendar: false,
            },
            size: 0,
            align: 1,
            volume: 30.,
            brightness: 70.,
            done: 40.,
            depth: FOLDERS.len(),
            fields: Fields::new(window, cx),
        }
    }
}

/// The application's menu, which the title bar shows in the skins of Windows and GNOME,
/// and a Mac at the top of the screen.
fn app_menus(mode: ThemeMode) -> [Menu; 3] {
    let theme = Menu::new("Theme").items([
        MenuItem::action("Light", LightTheme).checked(!mode.is_dark()),
        MenuItem::action("Dark", DarkTheme).checked(mode.is_dark()),
    ]);
    [
        Menu::new("File").items([
            MenuItem::action("New Window", NewWindow),
            MenuItem::action("Open…", OpenFile),
            MenuItem::action("Save", SaveFile),
            MenuItem::separator(),
            MenuItem::action("Quit", Quit),
        ]),
        // A field of text does these: without one in focus they can't be chosen.
        Menu::new("Edit").items([
            MenuItem::os_action("Cut", gpui::base::input::Cut, OsAction::Cut),
            MenuItem::os_action("Copy", gpui::base::input::Copy, OsAction::Copy),
            MenuItem::os_action("Paste", gpui::base::input::Paste, OsAction::Paste),
        ]),
        Menu::new("View").items([MenuItem::submenu(theme)]),
    ]
}

/// Sets the mode, and over the theme's own values the system's font and, if it has one,
/// its accent. This is the window's theme, which the controls take.
fn apply_theme(mode: ThemeMode, window: Option<&mut Window>, cx: &mut App) {
    Theme::change(mode, window, cx);
    let family = system_font::family(cx);
    Theme::update(cx, |theme| {
        theme.font_family = family;
        theme.window_radius = WINDOW_RADIUS;
    });
    if let Some(accent) = accent::current(cx) {
        Theme::update(cx, |theme| {
            theme.primary = accent.color();
            theme.primary_foreground = accent.foreground();
        });
    }
    // The menu's check follows.
    cx.set_menus(app_menus(mode));
    cx.refresh_windows();
}

/// The system's light or dark mode, to start in. On Linux "light" cannot be told apart
/// from "not yet known", so a light system always waits the full [`APPEARANCE_WAIT`].
async fn system_mode(cx: &mut AsyncApp) -> ThemeMode {
    let read = |cx: &mut AsyncApp| ThemeMode::from(cx.update(|cx| cx.window_appearance()));
    if cfg!(target_os = "linux") {
        let deadline = Instant::now() + APPEARANCE_WAIT;
        while !read(cx).is_dark() && Instant::now() < deadline {
            cx.background_executor().timer(APPEARANCE_POLL).await;
        }
    }
    read(cx)
}

/// Opens the window. The task is the opening: dropping it before it finishes cancels it.
fn open_gallery(mode: ThemeMode, cx: &mut App) -> Task<Result<(), String>> {
    let options = WindowOptions {
        titlebar: Some(TitleBar::title_bar_options()),
        window_decorations: Some(WindowDecorations::Client),
        ..TitleBar::window_options()
    };
    let opened = gpui::open_window(options, cx, move |window, cx| {
        apply_theme(mode, Some(window), cx);
        cx.new(|cx| Gallery::new(window, cx))
    });
    cx.spawn(async move |_| {
        opened
            .await
            .map(|_| ())
            .map_err(|error| format!("{error:?}"))
    })
}

/// The title, and the choice of what the page shows.
fn title_bar(cx: &App) -> impl IntoElement {
    let mode = if cx.theme().mode.is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    rsx! {
        <TitleBar::new h={px(TITLE_BAR_HEIGHT)}>
            <div class="flex-1 flex items-center justify-between">
                <div class="flex items-center" gap_2>
                    <AppMenuBar("app-menu") />
                    <Label("Gallery") />
                </div>
                // Occluded, so that Windows takes no press here for a drag of the window.
                <div class="flex items-center" pr_2 gap_2 occlude>
                    <Select("platform") accessibility_label="Platform"
                        options={[
                            (Skin::Mac, "macOS"),
                            (Skin::Windows, "Windows 11"),
                            (Skin::Adwaita, "Adwaita"),
                        ]}
                        selected={skin(cx)}
                        on_change={|chosen: &Skin, _, cx| set_skin(cx, *chosen)} />
                    <Select("theme") accessibility_label="Theme"
                        options={[(ThemeMode::Light, "Light"), (ThemeMode::Dark, "Dark")]}
                        selected={mode}
                        on_change={|chosen: &ThemeMode, window, cx| {
                            apply_theme(*chosen, Some(window), cx);
                        }} />
                </div>
            </div>
        </TitleBar::new>
    }
}

/// One control's examples under the path to its page. The gallery has no page of all
/// controls, so "Controls" is no link.
fn section(name: &'static str, examples: Div) -> Div {
    rsx! {
        <div class="flex flex-col" gap_4>
            // In a row of its own, to be no wider than its path.
            <div class="flex">{Breadcrumb::new().child("Controls").child(name)}</div>
            <div debug_selector={move || format!("row-{name}")}>{examples}</div>
        </div>
    }
}

fn breadcrumbs(depth: usize, cx: &mut Context<Gallery>) -> Div {
    let view = cx.entity();
    let path = Breadcrumb::new().children(FOLDERS.iter().take(depth).enumerate().map(
        |(index, folder)| {
            let view = view.clone();
            BreadcrumbItem::new(*folder).on_click(move |_, _, cx| {
                view.update(cx, |view, cx| {
                    view.depth = index + 1;
                    cx.notify();
                });
            })
        },
    ));
    rsx! {
        <div class="flex flex-col items-start" gap_3>
            // In a box of its own, for tests to find.
            <div debug_selector={|| "folders".to_owned()}>{path}</div>
            {Breadcrumb::new()
                .child(BreadcrumbItem::new("Home").on_click(|_, _, _| {}))
                .child(BreadcrumbItem::new("Disabled").disabled(true))
                .child("Reports")}
            <Button("whole-path") label="Show the whole path"
                onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                    view.depth = FOLDERS.len();
                })} />
        </div>
    }
}

fn buttons(cx: &mut Context<Gallery>) -> Div {
    rsx! {
        <div class="flex flex-wrap items-center" gap_3>
            <Button("standard") label="Button"
                onClick={rsx_listener!(cx, notify, |view, _, _, _| {
                    view.clicks += 1;
                })} />
            <Button("primary") primary label="Primary" />
            <Button("icon-label") icon={IconName::Check} label="With icon" />
            <Button("icon") icon={IconName::Plus} accessibility_label="Add" tooltip="Add" />
            <Button("disabled") disabled={true} label="Disabled" />
            <Button("disabled-primary") primary disabled={true} label="Disabled" />
        </div>
    }
}

/// A field of four lines with more to scroll, one that grows and a disabled one.
fn textareas(fields: &Fields) -> Div {
    let width = px(200.);
    rsx! {
        <div class="flex flex-wrap items-center" gap_3>
            {Textarea::new(&fields.notes).aria_label("Notes").w(width)}
            {Textarea::new(&fields.grows).w(width)}
            {Textarea::new(&fields.locked).aria_label("Disabled").disabled(true).w(width)}
        </div>
    }
}

/// Fields with a placeholder, with text, with a password and disabled.
fn inputs(fields: &Fields) -> Div {
    let width = px(160.);
    rsx! {
        <div class="flex flex-wrap items-center" gap_3>
            {Input::new(&fields.name).w(width)}
            {Input::new(&fields.city).aria_label("City").w(width)}
            {Input::new(&fields.password).aria_label("Password").w(width)}
            {Input::new(&fields.disabled).aria_label("Disabled").disabled(true).w(width)}
        </div>
    }
}

/// Numbers from 0 to 10 and in tenths, one without buttons and one disabled.
fn number_inputs(fields: &Fields) -> Div {
    let width = px(140.);
    rsx! {
        <div class="flex flex-wrap items-center" gap_3>
            {NumberInput::new(&fields.count).min(0.).max(10.)
                .accessibility_label("Count").w(width)}
            {NumberInput::new(&fields.ratio).min(0.).max(1.)
                .accessibility_label("Ratio").w(width)}
            {NumberInput::new(&fields.typed).accessibility_label("Year").stepper(false).w(width)}
            {NumberInput::new(&fields.fixed).accessibility_label("Disabled").disabled(true).w(width)}
        </div>
    }
}

/// A combo box of each way to follow the text, a disabled one and a select with a search.
fn comboboxes(fields: &Fields, country: usize, cx: &mut Context<Gallery>) -> Div {
    let view = cx.entity();
    let width = px(180.);
    rsx! {
        <div class="flex flex-wrap items-center" gap_3>
            {Combobox::new(&fields.filtered)
                .options(FONTS)
                .accessibility_label("Font, filtered")
                .w(width)}
            {Combobox::new(&fields.highlighted)
                .options(FONTS)
                .matching(ComboboxMatching::Highlight)
                .accessibility_label("Font, highlighted")
                .w(width)}
            {Combobox::new(&fields.unused)
                .options(FONTS)
                .accessibility_label("Disabled")
                .disabled(true)
                .w(width)}
            <Select("country") accessibility_label="Country" searchable={true}
                options={(0..COUNTRIES.len()).zip(COUNTRIES)} selected={country}
                on_change={move |chosen: &usize, _, cx| {
                    view.update(cx, |view, cx| {
                        view.country = *chosen;
                        cx.notify();
                    });
                }} />
        </div>
    }
}

fn selects(fruit: Fruit, cx: &mut Context<Gallery>) -> Div {
    let view = cx.entity();
    rsx! {
        <div class="flex flex-wrap items-center" gap_3>
            <Select("fruit") accessibility_label="Fruit" options={FRUITS} selected={fruit}
                on_change={move |chosen: &Fruit, _, cx| {
                    view.update(cx, |view, cx| {
                        view.fruit = *chosen;
                        cx.notify();
                    });
                }} />
            <Select("disabled-fruit") accessibility_label="Fruit" options={FRUITS}
                selected={Fruit::Apple} disabled={true} />
        </div>
    }
}

fn sidebars(sample: Fruit, cx: &mut Context<Gallery>) -> Div {
    let view = cx.entity();
    let border = cx.theme().border;
    rsx! {
        <div class="flex border-1" h_48 border_color={border}
            debug_selector={|| "sample".to_owned()}>
            <Sidebar("sample") accessibility_label="Fruit" items={FRUITS} selected={sample}
                w={px(SIDEBAR_WIDTH)}
                on_change={move |chosen: &Fruit, _, cx| {
                    view.update(cx, |view, cx| {
                        view.sample = *chosen;
                        cx.notify();
                    });
                }} />
        </div>
    }
}

fn switches(wifi: bool, quiet: bool, cx: &mut Context<Gallery>) -> Div {
    rsx! {
        <div class="flex flex-wrap items-center" gap_6>
            <Switch("wifi") label="Wi-Fi" checked={wifi}
                on_change={rsx_listener!(cx, notify, |view, checked: &bool, _, _| {
                    view.wifi = *checked;
                })} />
            <Switch("quiet") accessibility_label="Quiet mode" tooltip="Quiet mode"
                checked={quiet}
                on_change={rsx_listener!(cx, notify, |view, checked: &bool, _, _| {
                    view.quiet = *checked;
                })} />
            <Switch("disabled-on") label="Disabled" checked={true} disabled={true} />
            <Switch("disabled-off") label="Disabled" disabled={true} />
        </div>
    }
}

/// One with controls, opened by a button, one with text, opened by a toggle, one on each
/// side, one without an arrow and a disabled one.
fn popovers(wifi: bool, fruit: Fruit, cx: &mut Context<Gallery>) -> Div {
    let gallery = cx.entity();
    let share = Popover::new("share")
        .trigger(Button::new("share-button").label("Share"))
        .content(move |_, _, cx| {
            let popover = cx.entity();
            let (network, chosen) = (gallery.clone(), gallery);
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap_3()
                .child(
                    Switch::new("share-wifi")
                        .label("Over Wi-Fi only")
                        .checked(wifi)
                        .on_change(move |checked, _, cx| {
                            network.update(cx, |view, cx| {
                                view.wifi = *checked;
                                cx.notify();
                            });
                        }),
                )
                .child(
                    Select::new("share-fruit")
                        .accessibility_label("Fruit")
                        .options(FRUITS)
                        .selected(fruit)
                        .on_change(move |value, _, cx| {
                            chosen.update(cx, |view, cx| {
                                view.fruit = *value;
                                cx.notify();
                            });
                        }),
                )
                .child(Button::new("share-done").primary().label("Done").on_click(
                    move |_, window, cx| {
                        popover.update(cx, |popover, cx| popover.dismiss(window, cx));
                    },
                ))
        });
    let text = |words: &'static str| div().child(words);
    let side = |id: &'static str, button: &'static str, label: &'static str, anchor| {
        Popover::new(id)
            .anchor(anchor)
            .trigger(Button::new(button).label(label))
            .child(text("A popover on this side."))
    };
    rsx! {
        <div class="flex flex-col items-start" gap_6>
            <div class="flex flex-wrap items-center" gap_3>
                {share}
                {Popover::new("details")
                    .trigger(Toggle::new("details-toggle").label("Details"))
                    .child(text("Edited today at noon."))}
                {Popover::new("plain")
                    .arrow(false)
                    .trigger(Button::new("plain-button").label("No arrow"))
                    .child(text("Without an arrow."))}
                {Popover::new("off")
                    .trigger(Button::new("off-button").label("Disabled").disabled(true))}
            </div>
            <div class="flex flex-wrap items-center" gap_3>
                {side("above", "above-button", "Above", Anchor::BottomCenter)}
                {side("below", "below-button", "Below", Anchor::TopCenter)}
                {side("left", "left-button", "Left", Anchor::RightCenter)}
                {side("right", "right-button", "Right", Anchor::LeftCenter)}
            </div>
        </div>
    }
}

/// One with controls inside, open at first, one with text, and a disabled one.
fn collapsibles(sections: [bool; 2], checks: Checks, cx: &mut Context<Gallery>) -> Div {
    let [accounts, about] = sections;
    let view = cx.entity();
    // Keeps whether the section at `index` is open.
    let keep = |index: usize| {
        let view = view.clone();
        move |open: &bool, _: &mut Window, cx: &mut App| {
            let open = *open;
            view.update(cx, |view, cx| {
                if let Some(section) = view.sections.get_mut(index) {
                    *section = open;
                    cx.notify();
                }
            });
        }
    };
    let mail = Checkbox::new("section-mail")
        .label("Mail")
        .checked(checks.mail)
        .on_change(cx.listener(|view, checked: &bool, _, cx| {
            view.checks.mail = *checked;
            cx.notify();
        }));
    let calendar = Checkbox::new("section-calendar")
        .label("Calendar")
        .checked(checks.calendar)
        .on_change(cx.listener(|view, checked: &bool, _, cx| {
            view.checks.calendar = *checked;
            cx.notify();
        }));
    // The content has no spacing of its own: the application gives it.
    let both = gpui::div()
        .flex()
        .flex_col()
        .gap_2()
        .child(mail)
        .child(calendar);
    rsx! {
        <div class="flex flex-col" w_96 gap_3>
            {Collapsible::new("accounts")
                .title("Accounts")
                .open(accounts)
                .on_change(keep(0))
                .content(both)}
            {Collapsible::new("about")
                .title("About")
                .open(about)
                .on_change(keep(1))
                .content(Label::new("The content is the application's own."))}
            {Collapsible::new("locked").title("Disabled").disabled(true)}
        </div>
    }
}

/// A dialog with a field, a dialog with text alone, a question and a message.
fn dialogs(fields: &Fields, cx: &mut Context<Gallery>) -> Div {
    let view = cx.entity();
    // Notes how a dialog was answered, and lets it close.
    let answer = |said: &'static str| {
        let view = view.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            view.update(cx, |view, cx| {
                view.answer = said;
                cx.notify();
            });
            true
        }
    };
    let rename = Dialog::new("rename")
        .trigger(Button::new("open-rename").label("Rename…"))
        .title("Rename the file")
        .child(Input::new(&fields.rename).aria_label("New name"))
        .footer(DialogClose::new().trigger(|button| button.label("Cancel")))
        .footer(DialogAction::new().trigger(|button| button.primary().label("Rename")))
        .on_ok(answer("renamed"))
        .on_cancel(answer("rename canceled"));
    let about = Dialog::new("about-dialog")
        .trigger(Button::new("open-about").label("About…"))
        .title("About")
        .overlay_closable(true)
        .close_button(true)
        .child("A click beside this dialog closes it, as Escape does.");
    let delete = AlertDialog::new("delete")
        .trigger(Button::new("open-delete").label("Delete…"))
        .title("Delete the file?")
        .description("Report.txt will be deleted. It cannot be brought back.")
        .confirm()
        .ok_text("Delete")
        .on_ok(answer("deleted"))
        .on_cancel(answer("delete canceled"));
    let message = AlertDialog::new("message")
        .trigger(Button::new("open-message").label("Message…"))
        .icon(gpui::component::Icon::new(IconName::Info).size_8())
        .title("The export is ready")
        .description("It is in your Documents folder.")
        .on_ok(answer("read"));
    rsx! {
        <div class="flex items-start" gap_3>
            {rename}
            {about}
            {delete}
            {message}
        </div>
    }
}

/// Tabs over a panel, the last disabled, and tabs with icons over nothing.
fn tabs(selected: [usize; 2], checks: Checks, cx: &mut Context<Gallery>) -> Div {
    let [settings, theme] = selected;
    let view = cx.entity();
    // Keeps the tab selected in the row at `index`.
    let keep = |index: usize| {
        let view = view.clone();
        move |tab: &usize, _: &mut Window, cx: &mut App| {
            let tab = *tab;
            view.update(cx, |view, cx| {
                if let Some(selected) = view.tabs.get_mut(index) {
                    *selected = tab;
                    cx.notify();
                }
            });
        }
    };
    // The content has no spacing of its own: the application gives it.
    let shown = if settings == 0 {
        gpui::div()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                Checkbox::new("tab-mail")
                    .label("Mail")
                    .checked(checks.mail)
                    .on_change(cx.listener(|view, checked: &bool, _, cx| {
                        view.checks.mail = *checked;
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("tab-calendar")
                    .label("Calendar")
                    .checked(checks.calendar)
                    .on_change(cx.listener(|view, checked: &bool, _, cx| {
                        view.checks.calendar = *checked;
                        cx.notify();
                    })),
            )
    } else {
        gpui::div().child(Label::new("The content is the application's own."))
    };
    rsx! {
        <div class="flex flex-col" w_96 gap_6>
            {Tabs::new("settings")
                .accessibility_label("Settings")
                .child(Tab::new().label("General"))
                .child(Tab::new().label("Accounts"))
                .child(Tab::new().label("Disabled").disabled(true))
                .selected_index(settings)
                .on_click(keep(0))
                .content(shown)}
            {Tabs::new("theme")
                .accessibility_label("Theme")
                .child(Tab::new().icon(IconName::Sun).label("Light"))
                .child(Tab::new().icon(IconName::Moon).label("Dark"))
                .child(
                    Tab::new()
                        .icon(IconName::Settings)
                        .accessibility_label("Custom")
                        .tooltip("Custom"),
                )
                .selected_index(theme)
                .on_click(keep(1))}
        </div>
    }
}

/// The rows of the `ListBox` page: a title and a description.
const PLACES: [(&str, &str); 8] = [
    ("Home", "Your own folder"),
    ("Desktop", "What is on the screen"),
    ("Documents", "Letters and reports"),
    ("Downloads", "From the network"),
    ("Music", "Songs and recordings"),
    ("Pictures", "Photos and drawings"),
    ("Videos", "Films and clips"),
    ("Trash", "Deleted files"),
];

/// A list that scrolls, with an icon and a description in each row.
fn list_boxes(place: usize, cx: &mut Context<Gallery>) -> Div {
    let rows = PLACES
        .iter()
        .enumerate()
        .map(|(index, &(title, description))| {
            let icon = match index {
                0 => IconName::Inbox,
                7 => IconName::Delete,
                _ => IconName::Folder,
            };
            ListRow::new(index, title)
                .description(description)
                .icon(icon)
        });
    let list = ListBox::new("places")
        .accessibility_label("Places")
        .rows(rows)
        .selected(place)
        .h(px(240.))
        .on_change(chosen(cx, |view, place| view.place = place));
    let name = PLACES.get(place).map_or("nothing", |&(title, _)| title);
    rsx! {
        <div class="flex flex-col w-full" gap_3 max_w={px(360.)}>
            {list}
            <Label(format!("Selected: {name}")) />
        </div>
    }
}

/// One that opens the browser, one that the application counts, a disabled one, and one
/// beside text.
fn links(followed: usize, cx: &mut Context<Gallery>) -> Div {
    const REPOSITORY: &str = "https://github.com/amsokol/gpui-kit-native-skin";
    rsx! {
        <div class="flex flex-col items-start" gap_3>
            <div class="flex flex-wrap items-center" gap_3>
                {Link::new("repository").href(REPOSITORY).tooltip(REPOSITORY).child("Repository")}
                {Link::new("count")
                    .child("Count a click")
                    .on_click(cx.listener(|view, _, _, cx| {
                        view.followed += 1;
                        cx.notify();
                    }))}
                {Link::new("disabled-link").disabled(true).child("Disabled")}
                <Label(format!("Followed {followed} times")) />
            </div>
            <div class="flex items-center" gap_1>
                <Label("The values are in") />
                {Link::new("values")
                    .href(format!("{REPOSITORY}/blob/main/reference/link.md"))
                    .child("the reference")}
            </div>
        </div>
    }
}

/// Two with text, one with an icon alone, and the disabled ones, on and off.
fn toggles(on: Toggles, cx: &mut Context<Gallery>) -> Div {
    let Toggles {
        bold,
        italic,
        starred,
    } = on;
    rsx! {
        <div class="flex flex-wrap items-center" gap_3>
            <Toggle("bold") label="Bold" checked={bold}
                onClick={rsx_listener!(cx, notify, |view, checked: &bool, _, _| {
                    view.toggles.bold = *checked;
                })} />
            <Toggle("italic") label="Italic" checked={italic}
                onClick={rsx_listener!(cx, notify, |view, checked: &bool, _, _| {
                    view.toggles.italic = *checked;
                })} />
            <Toggle("starred") icon={IconName::Star} accessibility_label="Starred"
                tooltip="Starred" checked={starred}
                onClick={rsx_listener!(cx, notify, |view, checked: &bool, _, _| {
                    view.toggles.starred = *checked;
                })} />
            <Toggle("disabled-on") label="Disabled" checked={true} disabled={true} />
            <Toggle("disabled-off") label="Disabled" disabled={true} />
        </div>
    }
}

/// One of three, any of three, three buttons and a disabled group.
fn toggle_groups(on: Groups, cx: &mut Context<Gallery>) -> Div {
    let Groups { side, marks, days } = on;
    let side_toggles = |id: [&'static str; 3]| {
        id.into_iter()
            .zip(["Left", "Center", "Right"])
            .zip(side)
            .map(|((id, label), on)| Toggle::new(id).label(label).checked(on))
    };
    let side_group = ToggleGroup::new("side")
        .segmented()
        .single()
        .children(side_toggles(["left", "center", "right"]))
        .on_click(cx.listener(|view, values: &Vec<bool>, _, cx| {
            set(&mut view.groups.side, values);
            cx.notify();
        }));
    let mark_group = ToggleGroup::new("marks")
        .segmented()
        .children(
            [
                ("star", "Starred", IconName::Star),
                ("heart", "Liked", IconName::Heart),
                ("eye", "Watched", IconName::Eye),
            ]
            .into_iter()
            .zip(marks)
            .map(|((id, name, icon), on)| {
                Toggle::new(id)
                    .icon(icon)
                    .accessibility_label(name)
                    .tooltip(name)
                    .checked(on)
            }),
        )
        .on_click(cx.listener(|view, values: &Vec<bool>, _, cx| {
            set(&mut view.groups.marks, values);
            cx.notify();
        }));
    let day_group = ToggleGroup::new("days")
        .children(
            ["Mon", "Tue", "Wed"]
                .into_iter()
                .zip(days)
                .map(|(day, on)| Toggle::new(day).label(day).checked(on)),
        )
        .on_click(cx.listener(|view, values: &Vec<bool>, _, cx| {
            set(&mut view.groups.days, values);
            cx.notify();
        }));
    let disabled_group = ToggleGroup::new("disabled-group")
        .segmented()
        .disabled(true)
        .children(side_toggles(["off-left", "off-center", "off-right"]));
    rsx! {
        <div class="flex flex-col items-start" gap_3>
            {side_group}
            {mark_group}
            {day_group}
            {disabled_group}
        </div>
    }
}

/// Takes the new values of a group, in the order of its toggles.
fn set(values: &mut [bool; 3], new: &[bool]) {
    for (value, new) in values.iter_mut().zip(new) {
        *value = *new;
    }
}

fn checkboxes(checks: Checks, cx: &mut Context<Gallery>) -> Div {
    let Checks {
        terms,
        mail,
        calendar,
    } = checks;
    rsx! {
        <div class="flex flex-wrap items-start" gap_6>
            <Checkbox("terms") label="I agree" checked={terms}
                on_change={rsx_listener!(cx, notify, |view, checked: &bool, _, _| {
                    view.checks.terms = *checked;
                })} />
            <div class="flex flex-col items-start" gap_2>
                <Checkbox("sync-all") label="Sync everything" checked={mail && calendar}
                    indeterminate={mail != calendar}
                    on_change={rsx_listener!(cx, notify, |view, checked: &bool, _, _| {
                        view.checks.mail = *checked;
                        view.checks.calendar = *checked;
                    })} />
                <Checkbox("sync-mail") label="Mail" checked={mail} ml_6
                    on_change={rsx_listener!(cx, notify, |view, checked: &bool, _, _| {
                        view.checks.mail = *checked;
                    })} />
                <Checkbox("sync-calendar") label="Calendar" checked={calendar} ml_6
                    on_change={rsx_listener!(cx, notify, |view, checked: &bool, _, _| {
                        view.checks.calendar = *checked;
                    })} />
            </div>
            <div class="flex flex-col items-start" gap_2>
                <Checkbox("disabled-checked") label="Disabled" checked={true} disabled={true} />
                <Checkbox("disabled-mixed") label="Disabled" indeterminate={true}
                    disabled={true} />
                <Checkbox("disabled-empty") label="Disabled" disabled={true} />
            </div>
            <Checkbox("bare") accessibility_label="Pin" tooltip="Pin" />
        </div>
    }
}

fn radios(size: usize, align: usize, cx: &mut Context<Gallery>) -> Div {
    let column = RadioGroup::vertical("size")
        .child("Small")
        .child("Medium")
        .child(Radio::new("large").label("Large").disabled(true))
        .selected_index(Some(size))
        .on_change(chosen(cx, |view, index| view.size = index));
    let row = RadioGroup::horizontal("align")
        .children(["Left", "Center", "Right"])
        .selected_index(Some(align))
        .on_change(chosen(cx, |view, index| view.align = index));
    let disabled = RadioGroup::vertical("disabled-radios")
        .children(["Disabled", "Disabled"])
        .selected_index(Some(0))
        .disabled(true);
    rsx! {
        <div class="flex flex-wrap items-start" gap_6>
            {column}
            {row}
            {disabled}
        </div>
    }
}

/// A command of a menu that changes what the page holds.
fn command(
    label: &'static str,
    cx: &mut Context<Gallery>,
    change: impl Fn(&mut Menus) + 'static,
) -> PopupMenuItem {
    let view = cx.entity();
    PopupMenuItem::new(label).on_click(move |_, cx| {
        view.update(cx, |view, cx| {
            view.menus.last = label;
            change(&mut view.menus);
            cx.notify();
        });
    })
}

/// A handler of an action of the File menu, which names it as the last command.
fn did<A>(
    name: &'static str,
    cx: &mut Context<Gallery>,
) -> impl Fn(&A, &mut Window, &mut App) + 'static {
    cx.listener(move |view, _: &A, _, cx| {
        view.menus.last = name;
        cx.notify();
    })
}

fn file_menu(cx: &mut Context<Gallery>) -> PopupMenu {
    // The keys of these are those bound to their actions.
    PopupMenu::new()
        .item(PopupMenuItem::new("New Window").action(Box::new(NewWindow)))
        .item(
            PopupMenuItem::new("Open…")
                .icon(IconName::FolderOpen)
                .action(Box::new(OpenFile)),
        )
        .item(PopupMenuItem::new("Save").action(Box::new(SaveFile)))
        .item(PopupMenuItem::new("Revert").disabled(true))
        .separator()
        .item(command("Delete", cx, |_| {}).icon(IconName::Delete))
}

fn view_menu(menus: Menus, cx: &mut Context<Gallery>) -> PopupMenu {
    let mut menu = PopupMenu::new().header("Sort By");
    for (index, name) in SORTS.into_iter().enumerate() {
        menu = menu
            .item(command(name, cx, move |menus| menus.sort = index).selected(menus.sort == index));
    }
    let hidden = command("Show Hidden Files", cx, |menus| {
        menus.hidden = !menus.hidden;
    })
    .checked(menus.hidden);
    let share = PopupMenu::new()
        .item(command("Mail", cx, |_| {}))
        .item(command("Messages", cx, |_| {}))
        .item(
            PopupMenuItem::new("More").submenu(PopupMenu::new().item(command("Print", cx, |_| {}))),
        );
    menu.separator()
        .item(hidden)
        .item(PopupMenuItem::new("Share").submenu(share))
}

fn menus(menus: Menus, cx: &mut Context<Gallery>) -> Div {
    let border = cx.theme().border;
    let area = PopupMenu::new()
        .item(command("Cut", cx, |_| {}))
        .item(command("Copy", cx, |_| {}).icon(IconName::Copy))
        .item(command("Paste", cx, |_| {}));
    let file = MenuButton::new("file-menu")
        .label("File")
        .menu(file_menu(cx));
    let view = MenuButton::new("view-menu")
        .label("View")
        .menu(view_menu(menus, cx));
    let more = MenuButton::new("more-menu")
        .icon(IconName::Ellipsis)
        .accessibility_label("More")
        .menu(PopupMenu::new().item(command("Settings", cx, |_| {})));
    rsx! {
        <div class="flex flex-col items-start" gap_3>
            <div class="flex flex-wrap items-center" gap_3>
                {file}
                {view}
                {more}
                {MenuButton::new("disabled-menu").label("Disabled").disabled(true)}
            </div>
            {ContextMenu::new("area-menu")
                .menu(area)
                .flex()
                .items_center()
                .justify_center()
                .w(px(320.))
                .h(px(96.))
                .rounded(px(8.))
                .border_1()
                .border_color(border)
                .child("Right-click here")}
            <Label(format!("Last command: {}", menus.last)) />
        </div>
    }
}

/// A handler that keeps what a control chose: a radio group's index, a slider's value.
fn chosen<T: Copy + 'static>(
    cx: &mut Context<Gallery>,
    keep: fn(&mut Gallery, T),
) -> impl Fn(&T, &mut Window, &mut App) + 'static {
    let view = cx.entity();
    move |value, _, cx| {
        view.update(cx, |view, cx| {
            keep(view, *value);
            cx.notify();
        });
    }
}

fn sliders(volume: f32, brightness: f32, cx: &mut Context<Gallery>) -> Div {
    rsx! {
        <div class="flex flex-col items-start" gap_3>
            <div class="flex items-center" gap_3>
                {Slider::new("volume").accessibility_label("Volume").value(volume).w_64()
                    .on_change(chosen(cx, |view, volume| view.volume = volume))}
                <Label(format!("Volume {volume}")) />
            </div>
            {Slider::new("brightness").accessibility_label("Brightness").value(brightness)
                .step(10.).w_64()
                .on_change(chosen(cx, |view, brightness| view.brightness = brightness))}
            {Slider::new("disabled-slider").accessibility_label("Disabled").value(40.)
                .disabled(true).w_64()}
        </div>
    }
}

/// A group with controls in its rows and rows that open something, and one with content
/// that is not a row.
fn group_boxes(gallery: &Gallery, cx: &mut Context<Gallery>) -> Div {
    let view = cx.entity();
    let open = move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
        view.update(cx, |view, cx| {
            view.opened += 1;
            cx.notify();
        });
    };
    let network = GroupBox::new("network")
        .title("Network")
        .description("How this computer connects.")
        .row(
            GroupRow::new("group-wifi", "Wi-Fi")
                .description("Home")
                .child(
                    Switch::new("group-wifi-switch")
                        .accessibility_label("Wi-Fi")
                        .checked(gallery.wifi)
                        .on_change(chosen(cx, |view, wifi| view.wifi = wifi)),
                ),
        )
        .row(
            GroupRow::new("group-fruit", "Fruit").child(
                Select::new("group-fruit-select")
                    .accessibility_label("Fruit")
                    .options(FRUITS)
                    .selected(gallery.fruit)
                    .on_change(chosen(cx, |view, fruit| view.fruit = fruit)),
            ),
        )
        .row(
            GroupRow::new("group-proxy", "Proxy")
                .description(format!("Opened {} times", gallery.opened))
                .icon(IconName::Globe)
                .on_click(open.clone()),
        )
        .row(
            GroupRow::new("group-vpn", "VPN")
                .icon(IconName::Moon)
                .disabled(true)
                .on_click(open),
        );
    let sound = GroupBox::new("sound")
        .title("Sound")
        .row(
            GroupRow::new("group-alerts", "Alerts")
                .icon(IconName::Bell)
                .child(Button::new("group-test").label("Test")),
        )
        .child(
            Slider::new("group-volume")
                .accessibility_label("Volume")
                .value(gallery.volume)
                .on_change(chosen(cx, |view, volume| view.volume = volume))
                .w_full(),
        );
    rsx! {
        <div class="flex flex-col w-full" gap_6 max_w={px(520.)}>
            {network}
            {sound}
        </div>
    }
}

fn progress_bars(done: f32, cx: &mut Context<Gallery>) -> Div {
    rsx! {
        <div class="flex flex-col items-start" gap_3>
            <div class="flex items-center" gap_3>
                {Progress::new("done").accessibility_label("Done").value(done).w_64()}
                <Label(format!("{done}%")) />
            </div>
            {Slider::new("progress-value").accessibility_label("Progress").value(done).w_64()
                .on_change(chosen(cx, |view, done| view.done = done))}
            {Progress::new("working").accessibility_label("Working").indeterminate(true).w_64()}
        </div>
    }
}

fn spinners() -> Div {
    rsx! {
        <div class="flex items-center" gap_6>
            <div class="flex items-center" gap_2>
                {Spinner::new("loading").accessibility_label("Loading")}
                <Label("Loading…") />
            </div>
            {Spinner::new("small").accessibility_label("Small").size(px(16.))}
        </div>
    }
}

/// Tooltips of elements of the application's own: placed by the element, built as GPUI
/// Kit's are, and on a high element, where GNOME's goes by the pointer.
fn tooltips(cx: &App) -> Div {
    let border = cx.theme().border;
    rsx! {
        <div class="flex items-center" gap_6>
            {gpui::div().id("placed").child("Hover me").native_tooltip("Placed by the element")}
            {gpui::div()
                .id("built")
                .child("Built as in GPUI Kit")
                .tooltip(|window, cx| Tooltip::new("Placed by the pointer").build(window, cx))}
            {gpui::div()
                .id("high")
                .flex()
                .items_center()
                .justify_center()
                .size(px(100.))
                .border_1()
                .border_color(border)
                .child("High")
                .native_tooltip("By the pointer on GNOME")}
        </div>
    }
}

/// The chosen control's page.
fn page(gallery: &Gallery, cx: &mut Context<Gallery>) -> Div {
    let shown = gallery.page;
    let content = match shown {
        Page::Button => rsx! {
            <div class="flex flex-col" gap_6>
                {section("Button", buttons(cx))}
                <Label(format!("Clicked {} times", gallery.clicks)) />
            </div>
        },
        Page::Breadcrumb => section("Breadcrumb", breadcrumbs(gallery.depth, cx)),
        Page::Checkbox => section("Checkbox", checkboxes(gallery.checks, cx)),
        Page::Collapsible => section(
            "Collapsible",
            collapsibles(gallery.sections, gallery.checks, cx),
        ),
        Page::Combobox => section("Combobox", comboboxes(&gallery.fields, gallery.country, cx)),
        Page::Dialog => rsx! {
            <div class="flex flex-col" gap_6>
                {section("Dialog", dialogs(&gallery.fields, cx))}
                <Label(format!("Last answer: {}", gallery.answer)) />
            </div>
        },
        Page::GroupBox => section("GroupBox", group_boxes(gallery, cx)),
        Page::Input => section("Input", inputs(&gallery.fields)),
        Page::Link => section("Link", links(gallery.followed, cx)),
        Page::ListBox => section("ListBox", list_boxes(gallery.place, cx)),
        Page::Menu => section("Menu", menus(gallery.menus, cx)),
        Page::NumberInput => section("NumberInput", number_inputs(&gallery.fields)),
        Page::Popover => section("Popover", popovers(gallery.wifi, gallery.fruit, cx)),
        Page::Progress => section("Progress", progress_bars(gallery.done, cx)),
        Page::Radio => section("Radio", radios(gallery.size, gallery.align, cx)),
        Page::Select => section("Select", selects(gallery.fruit, cx)),
        Page::Sidebar => section("Sidebar", sidebars(gallery.sample, cx)),
        Page::Slider => section("Slider", sliders(gallery.volume, gallery.brightness, cx)),
        Page::Spinner => section("Spinner", spinners()),
        Page::Switch => section("Switch", switches(gallery.wifi, gallery.quiet, cx)),
        Page::Tabs => section("Tabs", tabs(gallery.tabs, gallery.checks, cx)),
        Page::Textarea => section("Textarea", textareas(&gallery.fields)),
        Page::Toggle => section("Toggle", toggles(gallery.toggles, cx)),
        Page::ToggleGroup => section("ToggleGroup", toggle_groups(gallery.groups, cx)),
        Page::Tooltip => section("Tooltip", tooltips(cx)),
    };
    rsx! {
        <div class="flex-1 flex flex-col" p_4
            debug_selector={move || format!("page-{shown:?}")}>
            {content}
        </div>
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        // The sidebar paints its own background into this corner of the window.
        let corner = window_corner_radii(window, cx).bottom_left;
        rsx! {
            // The actions of the menus, heard from wherever the focus is.
            <div class="size-full flex flex-col"
                on_action={|_: &LightTheme, window, cx| {
                    apply_theme(ThemeMode::Light, Some(window), cx);
                }}
                on_action={|_: &DarkTheme, window, cx| {
                    apply_theme(ThemeMode::Dark, Some(window), cx);
                }}
                on_action={did::<NewWindow>("New Window", cx)}
                on_action={did::<OpenFile>("Open…", cx)}
                on_action={did::<SaveFile>("Save", cx)}>
                {title_bar(cx)}
                <div class="flex-1 flex overflow-hidden">
                    <Sidebar("pages") accessibility_label="Controls" items={PAGES}
                        selected={self.page} w={px(SIDEBAR_WIDTH)} rounded_bl={corner}
                        on_change={move |chosen: &Page, _, cx| {
                            view.update(cx, |view, cx| {
                                view.page = *chosen;
                                cx.notify();
                            });
                        }} />
                    {page(self, cx)}
                </div>
            </div>
        }
    }
}

/// Applies the theme again, after the accent color or the font changed.
fn reapply_theme(cx: &mut App) {
    apply_theme(cx.theme().mode, None, cx);
    cx.refresh_windows();
}

fn main() {
    gpui::application()
        .with_assets(gpui::assets::Assets)
        .run(|cx: &mut App| {
            gpui::init(cx);
            cx.bind_keys([
                KeyBinding::new("ctrl-n", NewWindow, None),
                KeyBinding::new("ctrl-o", OpenFile, None),
                KeyBinding::new("ctrl-s", SaveFile, None),
            ]);
            cx.on_action(|_: &Quit, cx| cx.quit());
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            // Read before opening the window, so that it starts with the accent.
            accent::init(cx);
            accent::watch(cx, reapply_theme);

            cx.spawn(async move |cx| {
                let mode = system_mode(cx).await;
                let font = system_font::read(cx).await;
                let opened = cx.update(|cx| {
                    system_font::set(cx, &font);
                    system_font::watch(cx, reapply_theme);
                    open_gallery(mode, cx)
                });
                if let Err(error) = opened.await {
                    eprintln!("failed to open window: {error}");
                    std::process::exit(1);
                }
                cx.update(|cx| cx.activate(true));
            })
            .detach();
        });
}
