//! 1320 DrumMachine: generated from compose; renders and answers its checks.

use ely_nsh_audio::{drum_machine};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drum_machine().drums(vec!["Kick".into(), "Hat".into()]).steps(vec![0x1111, 0xAAAA, 0]).patterns(vec!["A".into(), "B".into()]).tempo(120.0).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[test]
fn drum_machine_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PLAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:play true").unwrap(), "missing {}; on screen: {:?}", "text:said:play true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DM_PATTERNS".into(), "QV0S0".into()), ("DM_PATTERN_WORDS".into(), "QV1S0 | QV1S1".into()), ("DM_PLAY".into(), "QV2S0".into()), ("DM_STEPS".into(), "QV3S0".into()), ("DM_STEP_WORDS".into(), "QV4S0 {track} {step} | QV4S1".into()), ("DM_TEMPO".into(), "QV5S0".into()), ("DM_TEMPO_WORDS".into(), "QV6S0 | QV6S1 | QV6S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drum_machine().drums(vec!["Kick".into(), "Hat".into()]).steps(vec![0x1111, 0xAAAA, 0]).patterns(vec!["A".into(), "B".into()]).tempo(120.0).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drum_machine().drums(vec!["Kick".into(), "Hat".into()]).steps(vec![0x1111, 0xAAAA, 0]).patterns(vec!["A".into(), "B".into()]).tempo(120.0).on_play(move |v: &bool| said.set(format!("play {v}").into())))))
}

#[test]
fn drum_machine_overrides_copy() {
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
