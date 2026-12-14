//! 0973 QuestionFillBlank: generated from compose; renders and answers its checks.

use ely_nsh_education::{QuestionFillBlankEvent, question_fill_blank};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_fill_blank().parts(vec!["Water boils at".into(), "degrees.".into()]).answers(vec!["100".into()]).on_answer(move |e: &QuestionFillBlankEvent| { let QuestionFillBlankEvent::Answer(_, n) = e; said.set(format!("right {n}").into()) })))
}

#[test]
fn question_fill_blank_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHECK BLANKS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:right 0").unwrap(), "missing {}; on screen: {:?}", "text:said:right 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FB_CHECK".into(), "QV0S0".into()), ("FB_GAP".into(), "QV1S0 {n}".into()), ("FB_TASK".into(), "QV2S0".into()), ("FB_WAS".into(), "QV3S0 {answer}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_fill_blank().parts(vec!["Water boils at".into(), "degrees.".into()]).answers(vec!["100".into()]).on_answer(move |e: &QuestionFillBlankEvent| { let QuestionFillBlankEvent::Answer(_, n) = e; said.set(format!("right {n}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_fill_blank().parts(vec!["Water boils at".into(), "degrees.".into()]).answers(vec!["100".into()]).on_answer(move |e: &QuestionFillBlankEvent| { let QuestionFillBlankEvent::Answer(_, n) = e; said.set(format!("right {n}").into()) })))
}

#[test]
fn question_fill_blank_overrides_copy() {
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
