//! 1235 ResourceList: generated from compose; renders and answers its checks.

use ely_nsh_devtools::{resource_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(resource_list().names(vec!["web-1".into(), "db-1".into()]).kinds(vec!["VM".into(), "Database".into()]).regions(vec!["eu".into(), "us".into()]).states(vec![0, 1]).on_select(move |i: &u32| said.set(format!("res {i}").into())))))
}

#[test]
fn resource_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:web-1").unwrap(), "missing {}; on screen: {:?}", "text:web-1", app.screen().texts());
    app.press("text:/^database$/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:web-1").unwrap(), "still shows {}; on screen: {:?}", "text:web-1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RX_CLEAR".into(), "QV0S0".into()), ("RX_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("RX_COUNT".into(), "QV2S0 {n}".into()), ("RX_EMPTY".into(), "QV3S0".into()), ("RX_FIND".into(), "QV4S0".into()), ("RX_FIND_HINT".into(), "QV5S0".into()), ("RX_KINDS".into(), "QV6S0".into()), ("RX_LABEL".into(), "QV7S0".into()), ("RX_SORT".into(), "QV8S0 {column}".into()), ("RX_STATES".into(), "QV9S0 | QV9S1 | QV9S2".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_devtools::copy::register();
    ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(resource_list().names(vec!["web-1".into(), "db-1".into()]).kinds(vec!["VM".into(), "Database".into()]).regions(vec!["eu".into(), "us".into()]).states(vec![0, 1]).on_select(move |i: &u32| said.set(format!("res {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_devtools::copy::register(); ely_nsh_base::copy::set("devtools", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(resource_list().names(vec!["web-1".into(), "db-1".into()]).kinds(vec!["VM".into(), "Database".into()]).regions(vec!["eu".into(), "us".into()]).states(vec![0, 1]).on_select(move |i: &u32| said.set(format!("res {i}").into())))))
}

#[test]
fn resource_list_overrides_copy() {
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
