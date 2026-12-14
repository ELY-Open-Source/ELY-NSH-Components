//! 0981 AnswerReview: generated from compose; renders and answers its checks.

use ely_nsh_education::{answer_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(answer_review().rows(vec![vec!["1".into(), "B".into(), "C".into(), "0".into()]]).reasons(vec!["C is the only even one.".into()])))
}

#[test]
fn answer_review_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:B").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:C is the only even one.").unwrap(), "missing {}; on screen: {:?}", "text:C is the only even one.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AW_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("AW_EMPTY".into(), "QV1S0".into()), ("AW_LABEL".into(), "QV2S0".into()), ("AW_PICK".into(), "QV3S0".into()), ("AW_SORT".into(), "QV4S0 {column}".into()), ("AW_WHY".into(), "QV5S0 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(answer_review().rows(vec![vec!["1".into(), "B".into(), "C".into(), "0".into()]]).reasons(vec!["C is the only even one.".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(answer_review().rows(vec![vec!["1".into(), "B".into(), "C".into(), "0".into()]]).reasons(vec!["C is the only even one.".into()])))
}

#[test]
fn answer_review_overrides_copy() {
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
