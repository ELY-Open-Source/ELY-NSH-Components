//! 0454 ScenarioSimulator: generated from compose; renders and answers its checks.

use ely_nsh_finance::{scenario_simulator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scenario_simulator().classes(vec!["EQ".into()]).sensitivities(vec![vec![1000.0, 0.0, 0.0]])))
}

#[test]
fn scenario_simulator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.set_environment("macos", |e| e.os = nsh_core::platform::Os::MacOs).unwrap();
    assert!(app.screen().matches("label:Equity shock").unwrap(), "missing {}; on screen: {:?}", "label:Equity shock", app.screen().texts());
    app.press_key("tab").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press_key("right").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Simulated P&L +1000").unwrap(), "missing {}; on screen: {:?}", "label:Simulated P&L +1000", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_BP".into(), "QV0S0 {value}".into()), ("SC_BY_CLASS".into(), "QV1S0".into()), ("SC_EQUITY".into(), "QV2S0".into()), ("SC_FX".into(), "QV3S0".into()), ("SC_PERCENT".into(), "QV4S0 {value}".into()), ("SC_PNL".into(), "QV5S0".into()), ("SC_RATES".into(), "QV6S0".into()), ("SC_SHOCK".into(), "QV7S0".into()), ("SC_TITLE".into(), "QV8S0".into()), ("SC_UNIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scenario_simulator().classes(vec!["EQ".into()]).sensitivities(vec![vec![1000.0, 0.0, 0.0]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scenario_simulator().classes(vec!["EQ".into()]).sensitivities(vec![vec![1000.0, 0.0, 0.0]])))
}

#[test]
fn scenario_simulator_overrides_copy() {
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
