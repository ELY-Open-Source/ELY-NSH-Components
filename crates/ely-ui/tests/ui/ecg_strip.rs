//! 0887 EcgStrip: generated from compose; renders and answers its checks.

use ely_nsh_medical::{ecg_strip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ecg_strip().beat(vec![0.0, 0.1, -0.2, 1.0, -0.4, 0.0, 0.3, 0.0]).rate(72.0).intervals(vec!["160 ms".into()]).leads(vec!["I".into(), "II".into()])))
}

#[test]
fn ecg_strip_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:160 MS").unwrap(), "missing {}; on screen: {:?}", "text:160 MS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EG_BPM".into(), "QV0S0".into()), ("EG_INTERVALS".into(), "QV1S0".into()), ("EG_INTERVAL_NAMES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("EG_LEAD".into(), "QV3S0".into()), ("EG_RATE".into(), "QV4S0".into()), ("EG_TRACE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ecg_strip().beat(vec![0.0, 0.1, -0.2, 1.0, -0.4, 0.0, 0.3, 0.0]).rate(72.0).intervals(vec!["160 ms".into()]).leads(vec!["I".into(), "II".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(ecg_strip().beat(vec![0.0, 0.1, -0.2, 1.0, -0.4, 0.0, 0.3, 0.0]).rate(72.0).intervals(vec!["160 ms".into()]).leads(vec!["I".into(), "II".into()])))
}

#[test]
fn ecg_strip_overrides_copy() {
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
