//! 0560 MortgageRateTable: generated from compose; renders and answers its checks.

use ely_nsh_banking::{mortgage_rate_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mortgage_rate_table().rows(vec![vec!["30Y".into(), "K".into(), "6.9%".into()], vec!["15Y".into(), "K".into(), "6.1%".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn mortgage_rate_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:15Y").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MR_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5".into()), ("MR_DOWN".into(), "QV1S0".into()), ("MR_EMPTY".into(), "QV2S0".into()), ("MR_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("MR_KIND".into(), "QV4S0".into()), ("MR_KINDS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("MR_SORT".into(), "QV6S0".into()), ("MR_TITLE".into(), "QV7S0".into()), ("MR_TRIGGER".into(), "QV8S0 {name} {field}".into()), ("MR_UP".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mortgage_rate_table().rows(vec![vec!["30Y".into(), "K".into(), "6.9%".into()], vec!["15Y".into(), "K".into(), "6.1%".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mortgage_rate_table().rows(vec![vec!["30Y".into(), "K".into(), "6.9%".into()], vec!["15Y".into(), "K".into(), "6.1%".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn mortgage_rate_table_overrides_copy() {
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
