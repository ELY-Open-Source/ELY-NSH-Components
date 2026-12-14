//! 0932 CourseCatalog: generated from compose; renders and answers its checks.

use ely_nsh_education::{course_catalog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_catalog().courses(vec!["Data Basics".into(), "Poetry Now".into()]).topics(vec!["Science".into(), "Arts".into()]).details(vec!["Beginner".into(), "Advanced".into()])))
}

#[test]
fn course_catalog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:POETRY NOW").unwrap(), "missing {}; on screen: {:?}", "text:POETRY NOW", app.screen().texts());
    app.press("text:SCIENCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:POETRY NOW").unwrap(), "still shows {}; on screen: {:?}", "text:POETRY NOW", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CT_CLEAR".into(), "QV0S0".into()), ("CT_FOUND".into(), "QV1S0 {n}".into()), ("CT_LABEL".into(), "QV2S0".into()), ("CT_PLACEHOLDER".into(), "QV3S0".into()), ("CT_SEARCH".into(), "QV4S0".into()), ("CT_TOPICS".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_catalog().courses(vec!["Data Basics".into(), "Poetry Now".into()]).topics(vec!["Science".into(), "Arts".into()]).details(vec!["Beginner".into(), "Advanced".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_catalog().courses(vec!["Data Basics".into(), "Poetry Now".into()]).topics(vec!["Science".into(), "Arts".into()]).details(vec!["Beginner".into(), "Advanced".into()])))
}

#[test]
fn course_catalog_overrides_copy() {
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
