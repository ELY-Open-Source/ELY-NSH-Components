//! 2492 UnitStatus: generated from compose; renders and answers its checks.

use ely_nsh_gov::{UnitStatusEvent, unit_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(unit_status().units(vec!["Car 12".into(), "Car 14".into()]).states(vec![0, 1]).on_set(move |e: &UnitStatusEvent| { let UnitStatusEvent::Set(u, s) = e; said.set(format!("set {u} {s}").into()) }))))
}

#[test]
fn unit_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Car 14$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("label:On scene").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:set 1 2").unwrap(), "missing {}; on screen: {:?}", "text:said:set 1 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("US_NONE".into(), "QV0S0".into()), ("US_STATES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("US_TOTALS".into(), "QV2S0".into()), ("US_UNITS".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(unit_status().units(vec!["Car 12".into(), "Car 14".into()]).states(vec![0, 1]).on_set(move |e: &UnitStatusEvent| { let UnitStatusEvent::Set(u, s) = e; said.set(format!("set {u} {s}").into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(unit_status().units(vec!["Car 12".into(), "Car 14".into()]).states(vec![0, 1]).on_set(move |e: &UnitStatusEvent| { let UnitStatusEvent::Set(u, s) = e; said.set(format!("set {u} {s}").into()) }))))
}

#[test]
fn unit_status_overrides_copy() {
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
