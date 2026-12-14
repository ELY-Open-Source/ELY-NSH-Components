//! 0987 PracticeGenerator: generated from compose; renders and answers its checks.

use ely_nsh_education::{practice_generator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(practice_generator().topics(vec!["Fractions".into()])))
}

#[test]
fn practice_generator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:GENERATE SET").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Choose a topic and at least one question type.").unwrap(), "missing {}; on screen: {:?}", "text:Choose a topic and at least one question type.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PG_BUILD".into(), "QV0S0".into()), ("PG_CLEAR".into(), "QV1S0".into()), ("PG_COUNT".into(), "QV2S0".into()), ("PG_KINDS".into(), "QV3S0".into()), ("PG_KIND_NAMES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("PG_LEVEL".into(), "QV5S0".into()), ("PG_LEVELS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("PG_MISSING".into(), "QV7S0".into()), ("PG_PICK".into(), "QV8S0".into()), ("PG_RESET".into(), "QV9S0".into()), ("PG_TITLE".into(), "QV10S0".into()), ("PG_TOPIC".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(practice_generator().topics(vec!["Fractions".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(practice_generator().topics(vec!["Fractions".into()])))
}

#[test]
fn practice_generator_overrides_copy() {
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
