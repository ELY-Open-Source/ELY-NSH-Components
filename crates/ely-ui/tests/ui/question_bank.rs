//! 0992 QuestionBank: generated from compose; renders and answers its checks.

use ely_nsh_education::{question_bank};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_bank().questions(vec!["Define mean.".into(), "Plot y = 2x.".into()]).kinds(vec!["Short".into(), "Graph".into()]).levels(vec!["Easy".into(), "Medium".into()]).on_add(move |v: &Vec<u32>| said.set(format!("add {v:?}").into()))))
}

#[test]
fn question_bank_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PLOT Y = 2X.").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:ADD 1 TO EXAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add [1]").unwrap(), "missing {}; on screen: {:?}", "text:said:add [1]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QK_ADD".into(), "QV0S0 {n}".into()), ("QK_CLEAR".into(), "QV1S0".into()), ("QK_HINT".into(), "QV2S0 {kind} {level}".into()), ("QK_LABEL".into(), "QV3S0".into()), ("QK_PLACEHOLDER".into(), "QV4S0".into()), ("QK_SEARCH".into(), "QV5S0".into()), ("QK_TYPES".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_bank().questions(vec!["Define mean.".into(), "Plot y = 2x.".into()]).kinds(vec!["Short".into(), "Graph".into()]).levels(vec!["Easy".into(), "Medium".into()]).on_add(move |v: &Vec<u32>| said.set(format!("add {v:?}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_bank().questions(vec!["Define mean.".into(), "Plot y = 2x.".into()]).kinds(vec!["Short".into(), "Graph".into()]).levels(vec!["Easy".into(), "Medium".into()]).on_add(move |v: &Vec<u32>| said.set(format!("add {v:?}").into()))))
}

#[test]
fn question_bank_overrides_copy() {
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
