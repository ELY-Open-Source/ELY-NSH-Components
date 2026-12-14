//! 2584 ModelCatalog: generated from compose; renders and answers its checks.

use ely_nsh_ai::{model_catalog};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_catalog().rows(vec![vec!["Atlas".into(), "Acme".into(), "200K".into(), "$3".into()], vec!["Lumen".into(), "Orbit".into(), "128K".into(), "$1".into()]]).kinds(vec!["Text".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn model_catalog_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Lumen$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MO_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("MO_COLUMN_SORT".into(), "QV1S0 {column}".into()), ("MO_DOWN".into(), "QV2S0".into()), ("MO_EMPTY".into(), "QV3S0".into()), ("MO_KEYS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("MO_KINDS".into(), "QV5S0".into()), ("MO_SORT".into(), "QV6S0".into()), ("MO_TITLE".into(), "QV7S0".into()), ("MO_TRIGGER".into(), "QV8S0 {name} {field}".into()), ("MO_UP".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_catalog().rows(vec![vec!["Atlas".into(), "Acme".into(), "200K".into(), "$3".into()], vec!["Lumen".into(), "Orbit".into(), "128K".into(), "$1".into()]]).kinds(vec!["Text".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(model_catalog().rows(vec![vec!["Atlas".into(), "Acme".into(), "200K".into(), "$3".into()], vec!["Lumen".into(), "Orbit".into(), "128K".into(), "$1".into()]]).kinds(vec!["Text".into()]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn model_catalog_overrides_copy() {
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
