//! 1289 GroupTrack: generated from compose; renders and answers its checks.

use ely_nsh_audio::{group_track};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_track().name("Drums").members(vec!["Kick".into(), "Snare".into()]).levels(vec![0.8, 0.6]).expanded(true).on_fold(move |v: &bool| said.set(format!("fold {v}").into())))))
}

#[test]
fn group_track_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FOLD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fold true").unwrap(), "missing {}; on screen: {:?}", "text:said:fold true", app.screen().texts());
    assert!(app.screen().matches("text:/2/").unwrap(), "missing {}; on screen: {:?}", "text:/2/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GT_FOLD".into(), "QV0S0 | QV0S1".into()), ("GT_HIDDEN".into(), "QV1S0 {n}".into()), ("GT_MUTE".into(), "QV2S0".into()), ("GT_WORDS".into(), "QV3S0 | QV3S1 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_track().name("Drums").members(vec!["Kick".into(), "Snare".into()]).levels(vec![0.8, 0.6]).expanded(true).on_fold(move |v: &bool| said.set(format!("fold {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(group_track().name("Drums").members(vec!["Kick".into(), "Snare".into()]).levels(vec![0.8, 0.6]).expanded(true).on_fold(move |v: &bool| said.set(format!("fold {v}").into())))))
}

#[test]
fn group_track_overrides_copy() {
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
