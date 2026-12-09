# gpui-kit-native-skin

A library of controls for GPUI Kit 0.13.0 that look like those of macOS, Windows 11 and
GNOME (Adwaita). Controls are added one at a time, as an application needs them.

## Commands

```bash
cargo run -p gallery
mise run gate     # before a commit: fmt, clippy, cargo-deny, cargo-shear, markdownlint, tests
mise run format   # format the Rust in place
```

`mise.toml` holds the tools and tasks; Rust comes from `rust-toolchain.toml`.

- Fix what the gate reports. Don't silence a check to make it pass.
- An exception in `deny.toml` (an ignored advisory or another license) needs a comment
  with the reason; ask the owner before adding one.
- markdownlint skips `.claude/skills/`, which holds unmodified copies.

## Layout

A Cargo workspace: the library is the root package, and `gallery/` is the application
that shows its controls and is used to try them. Shared versions are in
`[workspace.dependencies]` and the lints in `[workspace.lints]`; a member takes both
with `workspace = true`. An application takes the library alone, so what only the
gallery needs, such as `gpui-rsx`, goes in `gallery/Cargo.toml`.

## Scope

The library holds controls, nothing else.

- A control takes what the window gives it: the theme's mode and colors, the font of the
  text around it, and settings the application passes in. It reads nothing from the
  system.
- Windows, title bars, themes, window state and reading the system's settings belong to
  the application. The gallery does that in `gallery/`, as an application would.
- The library patches no dependency. A control asks for what its system draws (bold,
  say) even where GPUI falls short; an application may patch GPUI itself, as the
  gallery does (below).

## Patched dependency

The gallery's, not the library's. `gallery/vendor/gpui-pre-wgpu/` is `gpui-pre-wgpu`
0.3.16, GPUI's text system and renderer on Linux, with one fix. Unpatched, it draws
every variable font at its default weight, so GNOME's UI font may have no bold.
`gallery/tests/font_weights.rs` fails without the fix.

- `[patch.crates-io]` is in the root `Cargo.toml` because Cargo reads it nowhere else.
  It builds the copy for this workspace alone, never for those who use the library.
- `gallery/vendor/gpui-pre-wgpu.patch` is the whole change to the registry's package.
  Edit nothing else there. The copy is the one `gpui-kit-rsx-app` has.
- The copy is not a workspace member, so the gate doesn't check it, and `cargo-deny`
  may not report an advisory for it. Keep upstream's style and its notice.
- When `gpui-kit` is updated, remove the `[patch]` and run
  `cargo test -p gallery --test font_weights`. If it passes, delete `gallery/vendor/`;
  if not, replace the copy with the new version and apply the patch again.

## Changelog

`CHANGELOG.md` records what changes for those who use the library or the gallery. Add
to it in the same change as every new control, feature, fix of behavior or look, and
removal, under "Unreleased". Don't change the version in `Cargo.toml` for it: the owner
decides when to release.

## Controls

- Behavior comes from `gpui::base` alone: clicks, focus, keyboard and accessibility.
  Don't write it here, and don't wrap `gpui::component`'s styled controls. Seven
  exceptions, each the owner's: `gpui::base` has no menu, so `src/menu/commands.rs` has
  the keys, highlight and closing of a menu of commands (2026-12-05) and of its
  submenus, `src/context_menu/` opens one by the system's presses and keys,
  `src/menu_button/` by Down, and `src/app_menu_bar/` moves along the application's
  menu bar and takes Alt and F10 (2026-12-07); its textarea keeps
  Tab to indent, so `src/input/field.rs` moves the focus out of a `Textarea` by the
  system's keys (2026-12-05); and its toggle group is a container alone, so
  `src/toggle_group/` works out the new values of a click, as GPUI Kit's group does
  (2026-12-07). Its dialog moves no focus, so `src/dialog/` moves it into an opening
  dialog and back as it closes (2026-12-07). Its combobox and select leave to the
  application how typed text picks options, so `src/menu/list.rs` matches it, and over a
  field `src/combobox/` opens the list on typing and lets Enter pass a closed one
  (2026-12-07). Its tree skips the first item when Down is pressed with nothing chosen,
  so `src/chooser.rs` chooses it (2026-12-08). Its number field disables only its own
  buttons at the end of the range, and the library draws its own, so `src/number_input/`
  disables them in Windows' and GNOME's skins, with the range that `NumberInput::min` and
  `max` tell it and `gpui::base::step_value` to check (2026-12-09).
- `gpui::base`'s popover only slides its panel into the window, so `src/popover/place.rs`
  picks the other side when there is no room (2026-12-07).
- Menus draw their panel and rows with `src/menu/`; the lists of options of `Select` and
  `Combobox` are `src/menu/list.rs`. A menu of commands is `src/menu/commands.rs` and
  `rows.rs`, for the field, the button, the area and the application's menu alike.
- `Sidebar` and `ListBox` share their behavior, `gpui::base`'s tree, in `src/chooser.rs`.
- `Input` and `Textarea` are one field, `src/input/field.rs`. A scrollbar takes its look
  from `src/scroll/`.
- A look is data: a pure function of `Skin` and the application's colors
  (`src/look.rs`), so that every skin is compiled and tested on Linux. Branch on
  the system only through `Skin`, never with `#[cfg(target_os)]`.
- Each skin is a feature (`macos`, `windows`, `adwaita`), all on by default. Put
  `#[cfg(feature = "…")]` on the `match` arm of a skin and on its function, such as
  `windows`, in every look. Unit tests name every skin, so they build with all three
  alone; the gate lints the library with each smaller set and runs `tests/features.rs`.
- Name the builder methods as GPUI Kit's control does, so that one can replace the other.
- The Mac skin shows the newest macOS, now 27 (the owner, 2026-12-05), with the values
  of Apple's macOS 27 UI kit for Sketch
  (<https://sketch.com/s/57153a31-3379-4737-8ac6-dbfd6525f052>). When Apple releases a
  newer macOS, move the skin to it.
- Liquid Glass belongs only to the controls that have it in that macOS, and the control
  itself draws it; never add it to a window of the gallery or of an application. With
  each new control, check whether it has Liquid Glass there: if it does, draw it; if
  not, don't. GPUI can't blur what is under an element, so the glass is imitated.
- Every control has `reference/<control>.md`: links to where each system's look is shown
  or specified, and the values in the code. Open the links when writing them. Say what
  no source gives; don't invent a source. Change the values and the file together.
- Keep no screenshots or pictures of the systems in the repository (the owner's choice:
  no license to distribute them).
- A new control comes with tests of its look and behavior, a page in
  `gallery/src/main.rs` and a row in the table of `README.md`.
- Nobody can see the window from here. Ask the owner to look at the gallery, and don't
  claim that a control looks right.
- Read no environment variables: the application decides what to force.

## Platforms

The library targets Linux, macOS and Windows, each on x86_64 and Arm64, but only Linux
x86_64 can be run here.

- GPUI clips only to rectangles, draws one border color per element and has no outline.
  A second edge or a focus ring is a child laid over the control (`overlay`).
- **CI is switched off for now** (the owner, 2026-12-04: much coding still to come), by
  `gh workflow disable CI`; the file stays. Turn it on only when the owner asks
  (`gh workflow enable CI`). Until then nothing checks the five other platforms.
- `.github/workflows/ci.yml` is the only check of the five other platforms. Don't claim
  that something works there beyond what it ran. Pin each action to the commit of a
  release at least 2 days old.
- The platforms are listed twice: the CI jobs, and `[graph].targets` in `deny.toml`.
  Change them together.

## Lints

`Cargo.toml` (`[workspace.lints]`) and `clippy.toml` hold the rules: `clippy::pedantic`
(except
`wildcard_imports`), no `unsafe` code, no unreachable `pub`, no `let _ =` on a
`#[must_use]` value, no `dbg!` or `println!` outside tests, and no panics (below).

- Fix the code rather than silence a lint. An `#[allow]` or `#[expect]` needs
  `reason = "…"`; ask the owner before adding one to production code.
- Don't remove or weaken a lint to make the gate pass.

## No panics in production code

Clippy denies panicking macros and calls (`[workspace.lints.clippy]` in `Cargo.toml`,
settings in
`clippy.toml`): `panic!`, `todo!`, `unimplemented!`, `unreachable!`, the `assert!` and
`debug_assert!` families, `unwrap`, `expect`, indexing and string slicing. Return a
`Result` or handle the case. The skills' examples use `.expect(…)`; don't copy that.

- Never add `#[allow]` or `#[expect]` for these lints in production code. If one looks
  unavoidable, or a dependency's macro triggers `disallowed_macros`, ask the owner.
- Tests may panic. Each crate root with tests (`src/lib.rs`, `gallery/src/main.rs`) has a
  `cfg_attr(test, allow(…))` for this. A file in `tests/` needs the same lints in an
  `#![allow(…)]` at its top.
- The lints don't catch every panic: integer overflow, division by zero, and panics
  inside dependencies remain possible.
- In a test module, import names one by one, not with `use super::*`. That glob also
  brings in `gpui::*`, whose `test` macro shadows `#[test]`, and the build fails with
  "recursion limit reached while expanding `#[test]`".

## Skills

For any GPUI work, use the skills in `.claude/skills/`: `gpui-kit` (setup, components,
GPUI mechanics, Coding Guides) and `gpui-kit-design-guides` (read before changing UI).
They are unmodified copies from the `v0.13.0` tag of
<https://github.com/longbridge/gpui-kit> (Apache-2.0). Don't edit them by hand.

How they apply here:

- The skills write `gpui_kit::`. This project aliases the crate as `gpui`, so write
  `gpui::` instead. The alias is required: GPUI derives and `rsx!` emit `gpui::` paths.
- The library is written with builder chains; `rsx!` is for the gallery.
- In an `rsx!` class, a spacing number means pixels: `w-16` is 16 px, not 64. For the
  rem scale, call the method as an attribute: `<div class="flex" w_16>`. Nothing fails
  when this is wrong.
- The design guides ask for sizes in rem. The skins instead use each system's pixel
  values: that is their purpose.

## Dependency quarantine

`.cargo/config.toml` stops Cargo (1.100+) from resolving a crate version published
less than 2 days ago.

- Never bypass it, even though Cargo's error message suggests
  `CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow`. Don't set that variable or
  `CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE`, and don't loosen the config. If a version
  is too new, take an older one or wait.
- Versions already in `Cargo.lock` are not rechecked, and a version with no publish
  time in the registry passes unchecked. Review `git diff Cargo.lock` after any
  command that may resolve dependencies.
- mise's `minimum_release_age` covers what mise resolves itself, such as the npm
  packages behind markdownlint, but not the exact versions in `mise.toml`. Check their
  publish time before setting or moving one, then run `mise lock` and commit
  `mise.lock` and `.mise/locks/`.
- Neither setting covers what is fetched by other means, such as the skills.
  Check the age by hand: at least 2 days.

## Updating dependencies

**When the `gpui-kit` version changes, update its skills in the same change.** The skills
must always come from the tag that matches the version in `Cargo.toml`, never from `main`.

1. Pick the newest `gpui-kit` release that has passed the quarantine, and set it in
   `Cargo.toml` as an exact version (`=X.Y.Z`). An application that uses this library
   needs the same version, so tell the owner.
2. Replace both skill folders whole. Clone the tag into a new temporary directory (`$tmp`):

   ```bash
   git clone --depth 1 --branch vX.Y.Z https://github.com/longbridge/gpui-kit "$tmp"
   rm -rf .claude/skills/gpui-kit .claude/skills/gpui-kit-design-guides
   cp -r "$tmp/skills/gpui-kit" "$tmp/skills/gpui-kit-design-guides" .claude/skills/
   ```

   If `$tmp/skills/` has other skills, or one of these two is gone, tell the owner.
3. Update this file and `README.md`: the versions, the skills tag, and the notes.
4. Run `mise run gate`, then the gallery. Review the `Cargo.lock` diff.

**Other dependencies.** Look at what has passed the quarantine at each update of
`gpui-kit` and after it.

- The library's `Cargo.toml` (root) names no version but the `=X.Y.Z` of `gpui-kit`: what
  it depends on besides moves in `Cargo.lock` (`cargo update -p <crate>`), not in the
  manifest.
- The gallery's `gallery/Cargo.toml` names its versions: change them there, then
  `cargo update -p <crate>` for the lock. `ashpd` stays at the version GPUI uses.
- Review the `Cargo.lock` diff after either.
