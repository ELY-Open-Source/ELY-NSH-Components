//! 0971 QuestionMultipleChoice: generated from compose; renders and answers its checks.

use ely_nsh_education::{QuestionMultipleChoiceEvent, question_multiple_choice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_multiple_choice().question("2 + 2?").options(vec!["3".into(), "4".into()]).answer(1).reason("Two pairs make four.").on_answer(move |e: &QuestionMultipleChoiceEvent| { let QuestionMultipleChoiceEvent::Answer(i, r) = e; said.set(format!("answer {i} {r}").into()) })))
}

#[test]
fn question_multiple_choice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CHECK ANSWER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:answer 1 true").unwrap(), "missing {}; on screen: {:?}", "text:said:answer 1 true", app.screen().texts());
    assert!(app.screen().matches("text:Two pairs make four.").unwrap(), "missing {}; on screen: {:?}", "text:Two pairs make four.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MC_CHECK".into(), "QV0S0".into()), ("MC_RIGHT".into(), "QV1S0".into()), ("MC_WRONG".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_multiple_choice().question("2 + 2?").options(vec!["3".into(), "4".into()]).answer(1).reason("Two pairs make four.").on_answer(move |e: &QuestionMultipleChoiceEvent| { let QuestionMultipleChoiceEvent::Answer(i, r) = e; said.set(format!("answer {i} {r}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_multiple_choice().question("2 + 2?").options(vec!["3".into(), "4".into()]).answer(1).reason("Two pairs make four.").on_answer(move |e: &QuestionMultipleChoiceEvent| { let QuestionMultipleChoiceEvent::Answer(i, r) = e; said.set(format!("answer {i} {r}").into()) })))
}

#[test]
fn question_multiple_choice_overrides_copy() {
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
