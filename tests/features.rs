//! Which skin a build takes, with any set of the features. `mise run test` runs this
//! with each set: the other tests name every skin, so they build with all three alone.

#![allow(clippy::disallowed_macros, reason = "tests may panic")]

use gpui_kit_native_skin::Skin;

#[test]
fn the_current_skin_is_the_systems_or_the_first_that_is_built() {
    let own = (cfg!(target_os = "macos") && cfg!(feature = "macos"))
        .then_some("Mac")
        .or((cfg!(target_os = "windows") && cfg!(feature = "windows")).then_some("Windows"));
    let first = if cfg!(feature = "adwaita") {
        "Adwaita"
    } else if cfg!(feature = "windows") {
        "Windows"
    } else {
        "Mac"
    };
    assert_eq!(format!("{:?}", Skin::current()), own.unwrap_or(first));
}
