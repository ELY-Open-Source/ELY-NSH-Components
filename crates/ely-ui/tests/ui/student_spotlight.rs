//! 0967 StudentSpotlight: generated from compose; renders and answers its checks.

use ely_nsh_education::{student_spotlight};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_spotlight().name("Lina Haddad").note("Best lab write-up").quote("The leaf gained mass in light.")))
}

#[test]
fn student_spotlight_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:The leaf gained mass in light.").unwrap(), "missing {}; on screen: {:?}", "text:The leaf gained mass in light.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SP_EMOJIS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("SP_NO_WORK".into(), "QV1S0".into()), ("SP_REACTIONS".into(), "QV2S0".into()), ("SP_REACT_WORDS".into(), "QV3S0 | QV3S1 {emoji} {n} | QV3S2".into()), ("SP_STATS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("SP_WORDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3 | QV5S4".into()), ("SP_WORK".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_spotlight().name("Lina Haddad").note("Best lab write-up").quote("The leaf gained mass in light.")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(student_spotlight().name("Lina Haddad").note("Best lab write-up").quote("The leaf gained mass in light.")))
}

#[test]
fn student_spotlight_overrides_copy() {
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
