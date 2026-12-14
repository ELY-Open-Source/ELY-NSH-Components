//! 0919 TemperatureTrend: generated from compose; renders and answers its checks.

use ely_nsh_medical::{temperature_trend};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(temperature_trend().values(vec![37.2, 38.4])))
}

#[test]
fn temperature_trend_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Fever Fever detected").unwrap(), "missing {}; on screen: {:?}", "label:Fever Fever detected", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TM_ENDS".into(), "QV0S0 | QV0S1".into()), ("TM_FEVER".into(), "QV1S0".into()), ("TM_FEVER_OFF".into(), "QV2S0".into()), ("TM_FEVER_ON".into(), "QV3S0".into()), ("TM_LATEST".into(), "QV4S0".into()), ("TM_RECENT".into(), "QV5S0".into()), ("TM_UNIT".into(), "QV6S0".into()), ("TM_UNITS".into(), "QV7S0 | QV7S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(temperature_trend().values(vec![37.2, 38.4])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(temperature_trend().values(vec![37.2, 38.4])))
}

#[test]
fn temperature_trend_overrides_copy() {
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
