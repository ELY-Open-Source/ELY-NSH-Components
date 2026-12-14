//! 0984 AutoGradeResult: generated from compose; renders and answers its checks.

use ely_nsh_education::{auto_grade_result};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(auto_grade_result().rows(vec![vec!["mean([2,4])".into(), "3".into(), "3".into(), "Pass".into()]]).passed(1).on_rerun(move || said.set("rerun".into()))))
}

#[test]
fn auto_grade_result_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:mean([2,4])").unwrap(), "missing {}; on screen: {:?}", "text:mean([2,4])", app.screen().texts());
    app.press("text:RE-RUN TESTS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rerun").unwrap(), "missing {}; on screen: {:?}", "text:said:rerun", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AG_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("AG_EMPTY".into(), "QV1S0".into()), ("AG_FOLLOW".into(), "QV2S0".into()), ("AG_FORMAT".into(), "QV3S0 {value}".into()), ("AG_LABEL".into(), "QV4S0".into()), ("AG_LEVELS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("AG_LOG".into(), "QV6S0".into()), ("AG_NO_LOG".into(), "QV7S0".into()), ("AG_PASSED".into(), "QV8S0".into()), ("AG_PAUSED".into(), "QV9S0".into()), ("AG_RERUN".into(), "QV10S0".into()), ("AG_SORT".into(), "QV11S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(auto_grade_result().rows(vec![vec!["mean([2,4])".into(), "3".into(), "3".into(), "Pass".into()]]).passed(1).on_rerun(move || said.set("rerun".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(auto_grade_result().rows(vec![vec!["mean([2,4])".into(), "3".into(), "3".into(), "Pass".into()]]).passed(1).on_rerun(move || said.set("rerun".into()))))
}

#[test]
fn auto_grade_result_overrides_copy() {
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
