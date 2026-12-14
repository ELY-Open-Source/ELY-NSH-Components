//! 1247 CostExplorer: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{cost_explorer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cost_explorer().services(vec!["Compute".into(), "Storage".into()]).days(vec!["Mon".into(), "Tue".into()]).costs(vec![vec![10.0, 20.0], vec![5.0, 5.0]]).previous(32.0).currency("$"))))
}

#[test]
fn cost_explorer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$40.00").unwrap(), "missing {}; on screen: {:?}", "text:$40.00", app.screen().texts());
    assert!(app.screen().matches("text:+25.0%").unwrap(), "missing {}; on screen: {:?}", "text:+25.0%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CX_BEFORE".into(), "QV0S0".into()), ("CX_DAILY".into(), "QV1S0".into()), ("CX_DOWN".into(), "QV2S0 {delta}".into()), ("CX_PERIOD".into(), "QV3S0".into()), ("CX_PERIODS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("CX_SHARE".into(), "QV5S0".into()), ("CX_SUM".into(), "QV6S0".into()), ("CX_TOTAL".into(), "QV7S0".into()), ("CX_UP".into(), "QV8S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cost_explorer().services(vec!["Compute".into(), "Storage".into()]).days(vec!["Mon".into(), "Tue".into()]).costs(vec![vec![10.0, 20.0], vec![5.0, 5.0]]).previous(32.0).currency("$"))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(cost_explorer().services(vec!["Compute".into(), "Storage".into()]).days(vec!["Mon".into(), "Tue".into()]).costs(vec![vec![10.0, 20.0], vec![5.0, 5.0]]).previous(32.0).currency("$"))))
}

#[test]
fn cost_explorer_overrides_copy() {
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
