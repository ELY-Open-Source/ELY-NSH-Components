//! 0972 QuestionMultiSelect: generated from compose; renders and answers its checks.

use ely_nsh_education::{question_multi_select};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_multi_select().question("Which are prime?").options(vec!["2".into(), "4".into(), "5".into()]).answers(vec![0, 2]).on_answer(move |v: &Vec<u32>| said.set(format!("answer {v:?}").into()))))
}

#[test]
fn question_multi_select_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CHECK ANSWERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:answer [2]").unwrap(), "missing {}; on screen: {:?}", "text:said:answer [2]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MS_ALL".into(), "QV0S0".into()), ("MS_CHECK".into(), "QV1S0".into()), ("MS_SCORE".into(), "QV2S0 {hit} {total} {miss}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_multi_select().question("Which are prime?").options(vec!["2".into(), "4".into(), "5".into()]).answers(vec![0, 2]).on_answer(move |v: &Vec<u32>| said.set(format!("answer {v:?}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_multi_select().question("Which are prime?").options(vec!["2".into(), "4".into(), "5".into()]).answers(vec![0, 2]).on_answer(move |v: &Vec<u32>| said.set(format!("answer {v:?}").into()))))
}

#[test]
fn question_multi_select_overrides_copy() {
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
