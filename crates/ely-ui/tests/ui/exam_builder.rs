//! 0993 ExamBuilder: generated from compose; renders and answers its checks.

use ely_nsh_education::{exam_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exam_builder().title("Unit 3 test").questions(vec!["Define mean.".into()]).points(vec![4.0]).chosen(vec!["Define mean.".into()]).on_publish(move || said.set("publish".into()))))
}

#[test]
fn exam_builder_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISH EXAM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:publish").unwrap(), "missing {}; on screen: {:?}", "text:said:publish", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("EB_ADD".into(), "QV0S0".into()), ("EB_ADD_ALL".into(), "QV1S0".into()), ("EB_BANK".into(), "QV2S0".into()), ("EB_COUNT".into(), "QV3S0 {n}".into()), ("EB_EMPTY".into(), "QV4S0".into()), ("EB_ITEMS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("EB_PUBLISH".into(), "QV6S0".into()), ("EB_REMOVE".into(), "QV7S0".into()), ("EB_REMOVE_ALL".into(), "QV8S0".into()), ("EB_SEARCH".into(), "QV9S0".into()), ("EB_TEST".into(), "QV10S0".into()), ("EB_TOTALS".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exam_builder().title("Unit 3 test").questions(vec!["Define mean.".into()]).points(vec![4.0]).chosen(vec!["Define mean.".into()]).on_publish(move || said.set("publish".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exam_builder().title("Unit 3 test").questions(vec!["Define mean.".into()]).points(vec![4.0]).chosen(vec!["Define mean.".into()]).on_publish(move || said.set("publish".into()))))
}

#[test]
fn exam_builder_overrides_copy() {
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
