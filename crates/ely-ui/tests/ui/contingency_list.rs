//! 2311 ContingencyList: generated from compose; renders and answers its checks.

use ely_nsh_energy::{contingency_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contingency_list().outages(vec!["Line A–B".into(), "T2".into()]).elements(vec!["Line C–D".into(), "T1".into()]).loading(vec![92.0, 118.0]))))
}

#[test]
fn contingency_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Line A–B").unwrap(), "missing {}; on screen: {:?}", "text:Line A–B", app.screen().texts());
    app.press("label:Violations").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:Line A–B").unwrap(), "still shows {}; on screen: {:?}", "text:Line A–B", app.screen().texts());
    assert!(app.screen().matches("text:118%").unwrap(), "missing {}; on screen: {:?}", "text:118%", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CL_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("CL_EMPTY".into(), "QV1S0".into()), ("CL_FILTERS".into(), "QV2S0 | QV2S1".into()), ("CL_SHOW".into(), "QV3S0".into()), ("CL_SORT".into(), "QV4S0 {column}".into()), ("CL_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contingency_list().outages(vec!["Line A–B".into(), "T2".into()]).elements(vec!["Line C–D".into(), "T1".into()]).loading(vec![92.0, 118.0]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contingency_list().outages(vec!["Line A–B".into(), "T2".into()]).elements(vec!["Line C–D".into(), "T1".into()]).loading(vec![92.0, 118.0]))))
}

#[test]
fn contingency_list_overrides_copy() {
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
