//! 0997 StudentProfile: generated from compose; renders and answers its checks.

use ely_nsh_education::{student_profile};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_profile().name("Lina Haddad").bio("Year 7 · 7B").details(vec!["0713".into(), "M. Haddad".into()]).needs(vec!["Extra time".into()])))
}

#[test]
fn student_profile_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:M. Haddad").unwrap(), "missing {}; on screen: {:?}", "text:M. Haddad", app.screen().texts());
    assert!(app.screen().matches("text:GUARDIAN").unwrap(), "missing {}; on screen: {:?}", "text:GUARDIAN", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SF_MARKS".into(), "QV0S0".into()), ("SF_RECORD".into(), "QV1S0".into()), ("SF_STATS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("SF_TERMS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("SF_UNIT".into(), "QV4S0".into()), ("SF_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_profile().name("Lina Haddad").bio("Year 7 · 7B").details(vec!["0713".into(), "M. Haddad".into()]).needs(vec!["Extra time".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_profile().name("Lina Haddad").bio("Year 7 · 7B").details(vec!["0713".into(), "M. Haddad".into()]).needs(vec!["Extra time".into()])))
}

#[test]
fn student_profile_overrides_copy() {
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
