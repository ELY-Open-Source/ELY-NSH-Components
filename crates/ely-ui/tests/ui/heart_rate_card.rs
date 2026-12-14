//! 0912 HeartRateCard: generated from compose; renders and answers its checks.

use ely_nsh_medical::{heart_rate_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(heart_rate_card().bpm(72.0).resting(60.0).recent(vec![64.0, 70.0, 72.0])))
}

#[test]
fn heart_rate_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:+12").unwrap(), "missing {}; on screen: {:?}", "text:+12", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HR_BPM".into(), "QV0S0".into()), ("HR_DOWN".into(), "QV1S0 {delta}".into()), ("HR_MIN".into(), "QV2S0".into()), ("HR_MINUTES".into(), "QV3S0".into()), ("HR_NOW".into(), "QV4S0".into()), ("HR_PERIOD".into(), "QV5S0".into()), ("HR_UP".into(), "QV6S0 {delta}".into()), ("HR_ZONES".into(), "QV7S0".into()), ("HR_ZONE_NAMES".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3 | QV8S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(heart_rate_card().bpm(72.0).resting(60.0).recent(vec![64.0, 70.0, 72.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(heart_rate_card().bpm(72.0).resting(60.0).recent(vec![64.0, 70.0, 72.0])))
}

#[test]
fn heart_rate_card_overrides_copy() {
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
