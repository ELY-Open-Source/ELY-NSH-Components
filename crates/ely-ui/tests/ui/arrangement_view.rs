//! 1273 ArrangementView: generated from compose; renders and answers its checks.

use ely_nsh_audio::{arrangement_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arrangement_view().sections(vec!["Intro".into(), "Verse".into()]).tracks(vec!["Drums".into(), "Bass".into()]).blocks(vec![0, 0, 0, 4, 1, 1, 4, 8]).bars(16).on_play(move |on: &bool| said.set(format!("play {on}").into())))))
}

#[test]
fn arrangement_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Play").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play true").unwrap(), "missing {}; on screen: {:?}", "text:said:play true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AV_KEYS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5 | QV0S6 | QV0S7".into()), ("AV_LABEL".into(), "QV1S0".into()), ("AV_LOOP".into(), "QV2S0".into()), ("AV_LOOP_WORDS".into(), "QV3S0 | QV3S1 | QV3S2 {start} {end} | QV3S3 {n}".into()), ("AV_TITLE".into(), "QV4S0".into()), ("AV_WORDS".into(), "QV5S0 {bars} | QV5S1 {section} {track} {bar}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arrangement_view().sections(vec!["Intro".into(), "Verse".into()]).tracks(vec!["Drums".into(), "Bass".into()]).blocks(vec![0, 0, 0, 4, 1, 1, 4, 8]).bars(16).on_play(move |on: &bool| said.set(format!("play {on}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arrangement_view().sections(vec!["Intro".into(), "Verse".into()]).tracks(vec!["Drums".into(), "Bass".into()]).blocks(vec![0, 0, 0, 4, 1, 1, 4, 8]).bars(16).on_play(move |on: &bool| said.set(format!("play {on}").into())))))
}

#[test]
fn arrangement_view_overrides_copy() {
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
