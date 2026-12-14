//! 0857 ProblemList: generated from compose; renders and answers its checks.

use ely_nsh_medical::{problem_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(problem_list().rows(vec![vec!["Hypertension".into(), "I10".into(), "2019".into(), "Active".into()], vec!["Ankle sprain".into(), "S93.4".into(), "2024".into(), "Resolved".into()]]).resolved(vec![1])))
}

#[test]
fn problem_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Hypertension").unwrap(), "missing {}; on screen: {:?}", "text:Hypertension", app.screen().texts());
    assert!(!app.screen().matches("text:Ankle sprain").unwrap(), "still shows {}; on screen: {:?}", "text:Ankle sprain", app.screen().texts());
    app.press("text:ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Ankle sprain").unwrap(), "missing {}; on screen: {:?}", "text:Ankle sprain", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PL_ADD".into(), "QV0S0".into()), ("PL_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("PL_EMPTY".into(), "QV2S0".into()), ("PL_LABEL".into(), "QV3S0".into()), ("PL_SHOW".into(), "QV4S0".into()), ("PL_SHOWS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("PL_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(problem_list().rows(vec![vec!["Hypertension".into(), "I10".into(), "2019".into(), "Active".into()], vec!["Ankle sprain".into(), "S93.4".into(), "2024".into(), "Resolved".into()]]).resolved(vec![1])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(problem_list().rows(vec![vec!["Hypertension".into(), "I10".into(), "2019".into(), "Active".into()], vec!["Ankle sprain".into(), "S93.4".into(), "2024".into(), "Resolved".into()]]).resolved(vec![1])))
}

#[test]
fn problem_list_overrides_copy() {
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
