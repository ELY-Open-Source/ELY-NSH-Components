//! 0445 SuitabilityQuiz: generated from compose; renders and answers its checks.

use ely_nsh_finance::{suitability_quiz};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(suitability_quiz().questions(vec!["Horizon?".into()]).options(vec![vec!["SHORT".into(), "LONG".into()]]).on_finish(move |a: &Vec<u32>| said.set(format!("done {a:?}").into()))))
}

#[test]
fn suitability_quiz_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LONG").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:done [1]").unwrap(), "missing {}; on screen: {:?}", "text:said:done [1]", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SQ_BACK".into(), "QV0S0".into()), ("SQ_COUNTER".into(), "QV1S0 {n} {total}".into()), ("SQ_ERROR".into(), "QV2S0".into()), ("SQ_FINISH".into(), "QV3S0".into()), ("SQ_FORMAT".into(), "QV4S0 {value}".into()), ("SQ_NEXT".into(), "QV5S0".into()), ("SQ_PROGRESS".into(), "QV6S0".into()), ("SQ_REQUIRED".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(suitability_quiz().questions(vec!["Horizon?".into()]).options(vec![vec!["SHORT".into(), "LONG".into()]]).on_finish(move |a: &Vec<u32>| said.set(format!("done {a:?}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(suitability_quiz().questions(vec!["Horizon?".into()]).options(vec![vec!["SHORT".into(), "LONG".into()]]).on_finish(move |a: &Vec<u32>| said.set(format!("done {a:?}").into()))))
}

#[test]
fn suitability_quiz_overrides_copy() {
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
