//! 2497 EventSecurityPlan: generated from compose; renders and answers its checks.

use ely_nsh_gov::{event_security_plan};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_security_plan().event("New Year concert").posts(vec![vec!["Gate A".into(), "12".into()]]).checks(vec!["Barriers set".into()]).on_check(move |v: &Vec<String>| said.set(format!("done {}", v.len()).into())))))
}

#[test]
fn event_security_plan_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Gate A$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Gate A$/i", app.screen().texts());
    app.press("text:/^Barriers set$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done 1").unwrap(), "missing {}; on screen: {:?}", "text:said:done 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EP_CHECKS".into(), "QV0S0".into()), ("EP_COLUMNS".into(), "QV1S0 | QV1S1".into()), ("EP_FACTS".into(), "QV2S0".into()), ("EP_FORMAT".into(), "QV3S0 {value}".into()), ("EP_META".into(), "QV4S0".into()), ("EP_NO_POSTS".into(), "QV5S0".into()), ("EP_POSTS".into(), "QV6S0".into()), ("EP_READY".into(), "QV7S0".into()), ("EP_SORT".into(), "QV8S0 {column}".into()), ("EP_TERMS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_security_plan().event("New Year concert").posts(vec![vec!["Gate A".into(), "12".into()]]).checks(vec!["Barriers set".into()]).on_check(move |v: &Vec<String>| said.set(format!("done {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(event_security_plan().event("New Year concert").posts(vec![vec!["Gate A".into(), "12".into()]]).checks(vec!["Barriers set".into()]).on_check(move |v: &Vec<String>| said.set(format!("done {}", v.len()).into())))))
}

#[test]
fn event_security_plan_overrides_copy() {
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
