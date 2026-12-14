//! 1442 MusicLibraryPicker: generated from compose; renders and answers its checks.

use ely_nsh_video::{music_library_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(music_library_picker().moods(vec!["Calm".into()]).tracks(vec!["Low Tide".into(), "Gull Song".into()]).lengths(vec!["3:05".into(), "2:40".into()]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[test]
fn music_library_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD TO TIMELINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:use 0").unwrap(), "missing {}; on screen: {:?}", "text:said:use 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MU_COUNT".into(), "QV0S0 {n}".into()), ("MU_CURRENT".into(), "QV1S0".into()), ("MU_LIST".into(), "QV2S0".into()), ("MU_MOODS".into(), "QV3S0".into()), ("MU_USE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(music_library_picker().moods(vec!["Calm".into()]).tracks(vec!["Low Tide".into(), "Gull Song".into()]).lengths(vec!["3:05".into(), "2:40".into()]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(music_library_picker().moods(vec!["Calm".into()]).tracks(vec!["Low Tide".into(), "Gull Song".into()]).lengths(vec!["3:05".into(), "2:40".into()]).on_use(move |i: &u32| said.set(format!("use {i}").into())))))
}

#[test]
fn music_library_picker_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
