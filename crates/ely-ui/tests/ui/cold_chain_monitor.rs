//! 0778 ColdChainMonitor: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{cold_chain_monitor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cold_chain_monitor().compartments(vec!["FRONT".into(), "REAR".into()]).temperatures(vec![3.0, 9.2]).limits(vec![2.0, 8.0])))
}

#[test]
fn cold_chain_monitor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:COLD-CHAIN ALARM").unwrap(), "missing {}; on screen: {:?}", "text:COLD-CHAIN ALARM", app.screen().texts());
    assert!(app.screen().matches("text:9.2").unwrap(), "missing {}; on screen: {:?}", "text:9.2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_ALARM".into(), "QV0S0".into()), ("CM_ALARM_BODY".into(), "QV1S0".into()), ("CM_DOOR".into(), "QV2S0".into()), ("CM_MARKS".into(), "QV3S0 | QV3S1".into()), ("CM_NOW".into(), "QV4S0".into()), ("CM_OFFSET".into(), "QV5S0".into()), ("CM_OPEN".into(), "QV6S0".into()), ("CM_SHUT".into(), "QV7S0".into()), ("CM_TREND".into(), "QV8S0".into()), ("CM_UNIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cold_chain_monitor().compartments(vec!["FRONT".into(), "REAR".into()]).temperatures(vec![3.0, 9.2]).limits(vec![2.0, 8.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cold_chain_monitor().compartments(vec!["FRONT".into(), "REAR".into()]).temperatures(vec![3.0, 9.2]).limits(vec![2.0, 8.0])))
}

#[test]
fn cold_chain_monitor_overrides_copy() {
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
