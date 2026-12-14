//! 0975 QuestionOrdering: generated from compose; renders and answers its checks.

use ely_nsh_education::{QuestionOrderingEvent, question_ordering};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_ordering().question("Order the water cycle").steps(vec!["Evaporation".into(), "Condensation".into()]).on_answer(move |e: &QuestionOrderingEvent| { let QuestionOrderingEvent::Answer(o, _) = e; said.set(format!("order {o:?}").into()) })))
}

#[test]
fn question_ordering_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHECK ORDER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order [1, 0]").unwrap(), "missing {}; on screen: {:?}", "text:said:order [1, 0]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("QO_CHECK".into(), "QV0S0".into()), ("QO_DOWN".into(), "QV1S0".into()), ("QO_SCORE".into(), "QV2S0 {n} {total}".into()), ("QO_UP".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_ordering().question("Order the water cycle").steps(vec!["Evaporation".into(), "Condensation".into()]).on_answer(move |e: &QuestionOrderingEvent| { let QuestionOrderingEvent::Answer(o, _) = e; said.set(format!("order {o:?}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(question_ordering().question("Order the water cycle").steps(vec!["Evaporation".into(), "Condensation".into()]).on_answer(move |e: &QuestionOrderingEvent| { let QuestionOrderingEvent::Answer(o, _) = e; said.set(format!("order {o:?}").into()) })))
}

#[test]
fn question_ordering_overrides_copy() {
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
