//! 0916 GlucoseTrend: generated from compose; renders and answers its checks.

use ely_nsh_medical::{glucose_trend};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(glucose_trend().times(vec!["08:00".into(), "12:00".into()]).values(vec![5.4, 11.2]).low(3.9).high(10.0)))
}

#[test]
fn glucose_trend_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:In target range Out of range").unwrap(), "missing {}; on screen: {:?}", "label:In target range Out of range", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GL_CHART".into(), "QV0S0".into()), ("GL_IN_RANGE".into(), "QV1S0".into()), ("GL_LATEST".into(), "QV2S0".into()), ("GL_NO".into(), "QV3S0".into()), ("GL_PERCENT".into(), "QV4S0 {value}".into()), ("GL_SERIES".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("GL_TIR".into(), "QV6S0".into()), ("GL_TITLE".into(), "QV7S0".into()), ("GL_UNIT".into(), "QV8S0".into()), ("GL_YES".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(glucose_trend().times(vec!["08:00".into(), "12:00".into()]).values(vec![5.4, 11.2]).low(3.9).high(10.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(glucose_trend().times(vec!["08:00".into(), "12:00".into()]).values(vec![5.4, 11.2]).low(3.9).high(10.0)))
}

#[test]
fn glucose_trend_overrides_copy() {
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
