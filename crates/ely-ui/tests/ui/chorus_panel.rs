//! 1357 ChorusPanel: generated from compose; renders and answers its checks.

use ely_nsh_audio::{chorus_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chorus_panel().motion(vec![0.8, 0.4]).mix(0.5).on_voices(move |i: &u32| said.set(format!("voices {i}").into())))))
}

#[test]
fn chorus_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:3").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:voices 1").unwrap(), "missing {}; on screen: {:?}", "text:said:voices 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_LFO".into(), "QV0S0".into()), ("CR_MIX".into(), "QV1S0".into()), ("CR_SHAPES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4".into()), ("CR_VOICES".into(), "QV3S0".into()), ("CR_VOICE_COUNTS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("CR_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 {value}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chorus_panel().motion(vec![0.8, 0.4]).mix(0.5).on_voices(move |i: &u32| said.set(format!("voices {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chorus_panel().motion(vec![0.8, 0.4]).mix(0.5).on_voices(move |i: &u32| said.set(format!("voices {i}").into())))))
}

#[test]
fn chorus_panel_overrides_copy() {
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
