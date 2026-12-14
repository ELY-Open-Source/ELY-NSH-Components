//! 0689 InventoryTable: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{inventory_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_table().rows(vec![vec!["LAMP".into(), "LP-1".into(), "3".into(), "5".into()], vec!["DESK".into(), "DK-1".into(), "40".into(), "5".into()]])))
}

#[test]
fn inventory_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DK-1").unwrap(), "missing {}; on screen: {:?}", "text:DK-1", app.screen().texts());
    app.press("label:Low stock only").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:DK-1").unwrap(), "still shows {}; on screen: {:?}", "text:DK-1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IN_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("IN_LABEL".into(), "QV1S0".into()), ("IN_LOW".into(), "QV2S0".into()), ("IN_LOW_HINT".into(), "QV3S0".into()), ("IN_OFF".into(), "QV4S0".into()), ("IN_ON".into(), "QV5S0".into()), ("IN_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 {name} | QV6S3 | QV6S4".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_table().rows(vec![vec!["LAMP".into(), "LP-1".into(), "3".into(), "5".into()], vec!["DESK".into(), "DK-1".into(), "40".into(), "5".into()]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_table().rows(vec![vec!["LAMP".into(), "LP-1".into(), "3".into(), "5".into()], vec!["DESK".into(), "DK-1".into(), "40".into(), "5".into()]])))
}

#[test]
fn inventory_table_overrides_copy() {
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
