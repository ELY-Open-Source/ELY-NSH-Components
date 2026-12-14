//! 0801 ExceptionReport: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{exception_report};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exception_report().causes(vec!["DELAY".into()]).counts(vec![12.0]).rows(vec![vec!["1Z999AA1".into(), "DELAY".into(), "NORDPOST".into(), "DEC 2".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn exception_report_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:1Z999AA1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ER_ADD".into(), "QV0S0".into()), ("ER_CAUSES".into(), "QV1S0".into()), ("ER_CLEAR".into(), "QV2S0".into()), ("ER_COLUMNS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("ER_COUNT".into(), "QV4S0 {n}".into()), ("ER_EMPTY".into(), "QV5S0".into()), ("ER_FILTERS".into(), "QV6S0".into()), ("ER_REMOVE".into(), "QV7S0 {name}".into()), ("ER_TABLE".into(), "QV8S0".into()), ("ER_UNIT".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exception_report().causes(vec!["DELAY".into()]).counts(vec![12.0]).rows(vec![vec!["1Z999AA1".into(), "DELAY".into(), "NORDPOST".into(), "DEC 2".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(exception_report().causes(vec!["DELAY".into()]).counts(vec![12.0]).rows(vec![vec!["1Z999AA1".into(), "DELAY".into(), "NORDPOST".into(), "DEC 2".into()]]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn exception_report_overrides_copy() {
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
