//! 1005 CourseBuilder: generated from compose; renders and answers its checks.

use ely_nsh_education::{course_builder};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_builder().modules(vec!["Basics".into(), "Charts".into()]).counts(vec!["1 item".into(), "1 item".into()]).items(vec!["Intro video".into(), "Bar charts".into()]).homes(vec![0, 1])))
}

#[test]
fn course_builder_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INTRO VIDEO").unwrap(), "missing {}; on screen: {:?}", "text:INTRO VIDEO", app.screen().texts());
    assert!(!app.screen().matches("text:BAR CHARTS").unwrap(), "still shows {}; on screen: {:?}", "text:BAR CHARTS", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CB_ADD".into(), "QV0S0".into()), ("CB_ADD_LABEL".into(), "QV1S0".into()), ("CB_CHECKED".into(), "QV2S0 {item}".into()), ("CB_DONE".into(), "QV3S0 {step}".into()), ("CB_DRAFT".into(), "QV4S0".into()), ("CB_EMPTY".into(), "QV5S0".into()), ("CB_ITEMS".into(), "QV6S0".into()), ("CB_KINDS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("CB_LIVE".into(), "QV8S0".into()), ("CB_MODULE".into(), "QV9S0 {n} {total} {step}".into()), ("CB_MODULES".into(), "QV10S0".into()), ("CB_PUBLISH".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_builder().modules(vec!["Basics".into(), "Charts".into()]).counts(vec!["1 item".into(), "1 item".into()]).items(vec!["Intro video".into(), "Bar charts".into()]).homes(vec![0, 1])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_builder().modules(vec!["Basics".into(), "Charts".into()]).counts(vec!["1 item".into(), "1 item".into()]).items(vec!["Intro video".into(), "Bar charts".into()]).homes(vec![0, 1])))
}

#[test]
fn course_builder_overrides_copy() {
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
