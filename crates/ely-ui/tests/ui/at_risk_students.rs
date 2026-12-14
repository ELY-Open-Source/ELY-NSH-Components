//! 1034 AtRiskStudents: generated from compose; renders and answers its checks.

use ely_nsh_education::{at_risk_students};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(at_risk_students().rows(vec![vec!["Omar Said".into(), "0.82".into(), "4 missed, falling quiz marks".into()]]).levels(vec![0]).on_notify(move |i: &u32| said.set(format!("notify {i}").into()))))
}

#[test]
fn at_risk_students_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Omar Said").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:NOTIFY ADVISOR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:notify 0").unwrap(), "missing {}; on screen: {:?}", "text:said:notify 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AR2_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("AR2_EMPTY".into(), "QV1S0".into()), ("AR2_LABEL".into(), "QV2S0".into()), ("AR2_LEVEL".into(), "QV3S0".into()), ("AR2_LEVELS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("AR2_NOTIFY".into(), "QV5S0".into()), ("AR2_SORT".into(), "QV6S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(at_risk_students().rows(vec![vec!["Omar Said".into(), "0.82".into(), "4 missed, falling quiz marks".into()]]).levels(vec![0]).on_notify(move |i: &u32| said.set(format!("notify {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(at_risk_students().rows(vec![vec!["Omar Said".into(), "0.82".into(), "4 missed, falling quiz marks".into()]]).levels(vec![0]).on_notify(move |i: &u32| said.set(format!("notify {i}").into()))))
}

#[test]
fn at_risk_students_overrides_copy() {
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
