//! 1134 WorkflowAutomation: generated from compose; renders and answers its checks.

use ely_nsh_saas::{workflow_automation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(workflow_automation().triggers(vec!["Invoice overdue".into(), "Seat added".into()]).fields(vec!["Plan".into()]).operators(vec!["is".into()]).steps(vec!["Email owner".into()]).on_save(move |e: &ely_nsh_saas::WorkflowAutomationEvent| { let ely_nsh_saas::WorkflowAutomationEvent::Save(t, _, s, _) = e; said.set(format!("save {t} {}", s.len()).into()) }))))
}

#[test]
fn workflow_automation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEAT ADDED").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE WORKFLOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:save 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:save 1 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WA_ADD_RULE".into(), "QV0S0".into()), ("WA_ADD_STEP".into(), "QV1S0".into()), ("WA_IF".into(), "QV2S0".into()), ("WA_JOINS".into(), "QV3S0 | QV3S1".into()), ("WA_LIMIT".into(), "QV4S0".into()), ("WA_ON".into(), "QV5S0".into()), ("WA_PREVIEW".into(), "QV6S0".into()), ("WA_REMOVE_RULE".into(), "QV7S0 {n}".into()), ("WA_RUNS".into(), "QV8S0".into()), ("WA_SAVE".into(), "QV9S0".into()), ("WA_STEP".into(), "QV10S0 {n}".into()), ("WA_STEP_KEYS".into(), "QV11S0 {name} | QV11S1 {name} | QV11S2 {name}".into()), ("WA_STOPPED".into(), "QV12S0".into()), ("WA_THEN".into(), "QV13S0".into()), ("WA_VALUE".into(), "QV14S0".into()), ("WA_WHEN".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(workflow_automation().triggers(vec!["Invoice overdue".into(), "Seat added".into()]).fields(vec!["Plan".into()]).operators(vec!["is".into()]).steps(vec!["Email owner".into()]).on_save(move |e: &ely_nsh_saas::WorkflowAutomationEvent| { let ely_nsh_saas::WorkflowAutomationEvent::Save(t, _, s, _) = e; said.set(format!("save {t} {}", s.len()).into()) }))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(workflow_automation().triggers(vec!["Invoice overdue".into(), "Seat added".into()]).fields(vec!["Plan".into()]).operators(vec!["is".into()]).steps(vec!["Email owner".into()]).on_save(move |e: &ely_nsh_saas::WorkflowAutomationEvent| { let ely_nsh_saas::WorkflowAutomationEvent::Save(t, _, s, _) = e; said.set(format!("save {t} {}", s.len()).into()) }))))
}

#[test]
fn workflow_automation_overrides_copy() {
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
