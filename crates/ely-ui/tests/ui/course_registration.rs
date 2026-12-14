//! 1012 CourseRegistration: generated from compose; renders and answers its checks.

use ely_nsh_education::{course_registration};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_registration().sections(vec!["BIO 101-A".into(), "CHEM 110-B".into()]).times(vec!["Mon 9:00".into(), "Mon 9:00".into()]).credits(vec![4.0, 4.0]).slots(vec![1, 1]).cap(18.0)))
}

#[test]
fn course_registration_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:BIO 101-A").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:CHEM 110-B").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:SCHEDULE CONFLICT").unwrap(), "missing {}; on screen: {:?}", "text:SCHEDULE CONFLICT", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_CLASH".into(), "QV0S0".into()), ("CR_CLASH_BODY".into(), "QV1S0".into()), ("CR_CREDITS".into(), "QV2S0".into()), ("CR_LABEL".into(), "QV3S0".into()), ("CR_OVER".into(), "QV4S0".into()), ("CR_OVER_BODY".into(), "QV5S0".into()), ("CR_READOUT".into(), "QV6S0 {n} {cap}".into()), ("CR_REGISTER".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_registration().sections(vec!["BIO 101-A".into(), "CHEM 110-B".into()]).times(vec!["Mon 9:00".into(), "Mon 9:00".into()]).credits(vec![4.0, 4.0]).slots(vec![1, 1]).cap(18.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(course_registration().sections(vec!["BIO 101-A".into(), "CHEM 110-B".into()]).times(vec!["Mon 9:00".into(), "Mon 9:00".into()]).credits(vec![4.0, 4.0]).slots(vec![1, 1]).cap(18.0)))
}

#[test]
fn course_registration_overrides_copy() {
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
