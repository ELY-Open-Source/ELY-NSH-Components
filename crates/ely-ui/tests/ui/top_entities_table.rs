//! 1071 TopEntitiesTable: generated from compose; renders and answers its checks.

use ely_nsh_saas::{top_entities_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(top_entities_table().names(vec!["Acme".into(), "Nord".into()]).values(vec![10.0, 30.0]).unit("USD").on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn top_entities_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:75.0%").unwrap(), "missing {}; on screen: {:?}", "text:75.0%", app.screen().texts());
    app.press("text:1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TE_CHART".into(), "QV0S0".into()), ("TE_CHECKED".into(), "QV1S0 {item}".into()), ("TE_COLUMNS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("TE_CUT".into(), "QV3S0".into()), ("TE_CUTS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("TE_EMPTY".into(), "QV5S0".into()), ("TE_LABEL".into(), "QV6S0".into()), ("TE_SHOW".into(), "QV7S0".into()), ("TE_SORT".into(), "QV8S0 {column}".into()), ("TE_TITLE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(top_entities_table().names(vec!["Acme".into(), "Nord".into()]).values(vec![10.0, 30.0]).unit("USD").on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(top_entities_table().names(vec!["Acme".into(), "Nord".into()]).values(vec![10.0, 30.0]).unit("USD").on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn top_entities_table_overrides_copy() {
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
