//! 1277 AutomationLane: generated from compose; renders and answers its checks.

use ely_nsh_audio::{automation_lane};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(automation_lane().parameters(vec!["Volume".into(), "Pan".into()]).points(vec![0.0, 0.2, 1.0, 0.8]).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn automation_lane_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WRITE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 1").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AL_CHECKED".into(), "QV0S0 {item}".into()), ("AL_CURVE".into(), "QV1S0".into()), ("AL_MODE".into(), "QV2S0".into()), ("AL_MODES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("AL_PARAMETER".into(), "QV4S0".into()), ("AL_PICK".into(), "QV5S0".into()), ("AL_PRESETS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4".into()), ("AL_WORDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3 | QV7S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(automation_lane().parameters(vec!["Volume".into(), "Pan".into()]).points(vec![0.0, 0.2, 1.0, 0.8]).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(automation_lane().parameters(vec!["Volume".into(), "Pan".into()]).points(vec![0.0, 0.2, 1.0, 0.8]).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn automation_lane_overrides_copy() {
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
