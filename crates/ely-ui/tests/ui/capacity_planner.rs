//! 2239 CapacityPlanner: generated from compose; renders and answers its checks.

use ely_nsh_industry::{capacity_planner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capacity_planner().weeks(vec!["W14".into(), "W15".into()]).lines(vec!["Line 1".into()]).loads(vec![vec![90.0, 130.0]]).capacity(120.0))))
}

#[test]
fn capacity_planner_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/120/").unwrap(), "missing {}; on screen: {:?}", "text:/120/", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CP_HOURS".into(), "QV0S0".into()), ("CP_OVER".into(), "QV1S0 {n} {cap}".into()), ("CP_OVERTIME".into(), "QV2S0".into()), ("CP_THUMB".into(), "QV3S0 {value}".into()), ("CP_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capacity_planner().weeks(vec!["W14".into(), "W15".into()]).lines(vec!["Line 1".into()]).loads(vec![vec![90.0, 130.0]]).capacity(120.0))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capacity_planner().weeks(vec!["W14".into(), "W15".into()]).lines(vec!["Line 1".into()]).loads(vec![vec![90.0, 130.0]]).capacity(120.0))))
}

#[test]
fn capacity_planner_overrides_copy() {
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
