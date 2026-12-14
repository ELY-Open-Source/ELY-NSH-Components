//! 0976 QuestionEssay: generated from compose; renders and answers its checks.

use ely_nsh_education::{question_essay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_essay().question("Why do leaves fall?").value("Trees save water in winter.").least(3).most(50).on_submit(move |_: &String| said.set("submit".into()))))
}

#[test]
fn question_essay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT ESSAY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:submit").unwrap(), "missing {}; on screen: {:?}", "text:said:submit", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QE_ANSWER".into(), "QV0S0".into()), ("QE_COUNT".into(), "QV1S0 {n} {least} {most}".into()), ("QE_HINT".into(), "QV2S0".into()), ("QE_SAVE".into(), "QV3S0".into()), ("QE_SUBMIT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_essay().question("Why do leaves fall?").value("Trees save water in winter.").least(3).most(50).on_submit(move |_: &String| said.set("submit".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_essay().question("Why do leaves fall?").value("Trees save water in winter.").least(3).most(50).on_submit(move |_: &String| said.set("submit".into()))))
}

#[test]
fn question_essay_overrides_copy() {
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
