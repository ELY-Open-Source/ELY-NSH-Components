//! 0694 CustomerList: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{customer_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_list().rows(vec![vec!["ANA".into(), "a@n.example".into(), "4".into(), "$310".into(), "APR 2".into()]]).segments(vec![3]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn customer_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ANA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CM_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("CM_EMPTY".into(), "QV1S0".into()), ("CM_SEGMENTS".into(), "QV2S0".into()), ("CM_SEGMENT_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CM_SEGMENT_NOTES".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("CM_TABLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_list().rows(vec![vec!["ANA".into(), "a@n.example".into(), "4".into(), "$310".into(), "APR 2".into()]]).segments(vec![3]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(customer_list().rows(vec![vec!["ANA".into(), "a@n.example".into(), "4".into(), "$310".into(), "APR 2".into()]]).segments(vec![3]).on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn customer_list_overrides_copy() {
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
