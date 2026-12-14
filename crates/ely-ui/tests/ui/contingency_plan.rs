//! 2466 ContingencyPlan: generated from compose; renders and answers its checks.

use ely_nsh_gov::{contingency_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contingency_plan().plan("Flood plan").version("v4").actions(vec![vec!["Watch gauges".into()], vec!["Close underpasses".into()]]).owners(vec![vec!["Water office".into()], vec!["Traffic police".into()]]))))
}

#[test]
fn contingency_plan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Watch gauges$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Watch gauges$/i", app.screen().texts());
    app.press("text:LEVEL III").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Close underpasses$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Close underpasses$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CP_ACTIONS".into(), "QV0S0".into()), ("CP_ACTIVATE".into(), "QV1S0".into()), ("CP_ACTIVE".into(), "QV2S0".into()), ("CP_ASK".into(), "QV3S0".into()), ("CP_LEVEL".into(), "QV4S0".into()), ("CP_LEVELS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("CP_NO".into(), "QV6S0".into()), ("CP_NONE".into(), "QV7S0".into()), ("CP_YES".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contingency_plan().plan("Flood plan").version("v4").actions(vec![vec!["Watch gauges".into()], vec!["Close underpasses".into()]]).owners(vec![vec!["Water office".into()], vec!["Traffic police".into()]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(contingency_plan().plan("Flood plan").version("v4").actions(vec![vec!["Watch gauges".into()], vec!["Close underpasses".into()]]).owners(vec![vec!["Water office".into()], vec!["Traffic police".into()]]))))
}

#[test]
fn contingency_plan_overrides_copy() {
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
