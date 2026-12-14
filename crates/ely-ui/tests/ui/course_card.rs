//! 0931 CourseCard: generated from compose; renders and answers its checks.

use ely_nsh_education::{course_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_card().title("Data Basics").summary("Tables and charts").progress(40.0).on_resume(move || said.set("resume".into()))))
}

#[test]
fn course_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RESUME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:resume").unwrap(), "missing {}; on screen: {:?}", "text:said:resume", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CC_ENROLL".into(), "QV0S0".into()), ("CC_FORMAT".into(), "QV1S0 {value}".into()), ("CC_NO_COVER".into(), "QV2S0".into()), ("CC_PROGRESS".into(), "QV3S0".into()), ("CC_RESUME".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_card().title("Data Basics").summary("Tables and charts").progress(40.0).on_resume(move || said.set("resume".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_card().title("Data Basics").summary("Tables and charts").progress(40.0).on_resume(move || said.set("resume".into()))))
}

#[test]
fn course_card_overrides_copy() {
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
