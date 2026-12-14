//! 0989 ClassRoster: generated from compose; renders and answers its checks.

use ely_nsh_education::{class_roster};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_roster().class("7B").rows(vec![vec!["Omar Said".into(), "0712".into(), "R. Said".into(), "81".into()], vec!["Lina Haddad".into(), "0713".into(), "M. Haddad".into(), "88".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn class_roster_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Lina Haddad").unwrap(), "missing {}; on screen: {:?}", "text:Lina Haddad", app.screen().texts());
    app.press("text:Lina Haddad").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RS_ADD".into(), "QV0S0".into()), ("RS_CLEAR".into(), "QV1S0".into()), ("RS_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("RS_EMPTY".into(), "QV3S0".into()), ("RS_LABEL".into(), "QV4S0".into()), ("RS_PLACEHOLDER".into(), "QV5S0".into()), ("RS_SEARCH".into(), "QV6S0".into()), ("RS_SIZE".into(), "QV7S0 {n}".into()), ("RS_SORT".into(), "QV8S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_roster().class("7B").rows(vec![vec!["Omar Said".into(), "0712".into(), "R. Said".into(), "81".into()], vec!["Lina Haddad".into(), "0713".into(), "M. Haddad".into(), "88".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(class_roster().class("7B").rows(vec![vec!["Omar Said".into(), "0712".into(), "R. Said".into(), "81".into()], vec!["Lina Haddad".into(), "0713".into(), "M. Haddad".into(), "88".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn class_roster_overrides_copy() {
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
