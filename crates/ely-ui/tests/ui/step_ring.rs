//! 0913 StepRing: generated from compose; renders and answers its checks.

use ely_nsh_medical::{step_ring};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(step_ring().steps(5000).goal(10000).values(vec!["3.6 KM".into()])))
}

#[test]
fn step_ring_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:3.6 KM").unwrap(), "missing {}; on screen: {:?}", "text:3.6 KM", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SK_FIELDS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("SK_GOAL_OF".into(), "QV1S0 {n}".into()), ("SK_MORE".into(), "QV2S0".into()), ("SK_PERCENT".into(), "QV3S0 {value}".into()), ("SK_RING".into(), "QV4S0".into()), ("SK_STEPS".into(), "QV5S0".into()), ("SK_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(step_ring().steps(5000).goal(10000).values(vec!["3.6 KM".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(step_ring().steps(5000).goal(10000).values(vec!["3.6 KM".into()])))
}

#[test]
fn step_ring_overrides_copy() {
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
