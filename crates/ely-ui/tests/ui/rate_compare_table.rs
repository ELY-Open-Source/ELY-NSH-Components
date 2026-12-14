//! 0716 RateCompareTable: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{rate_compare_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rate_compare_table().carriers(vec!["NORDPOST".into(), "FJORDEX".into()]).features(vec!["PRICE".into()]).values(vec![vec!["$12".into(), "$15".into()]]).best("NORDPOST").on_book(move |i: &u32| said.set(format!("book {i}").into()))))
}

#[test]
fn rate_compare_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:FJORDEX").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:BOOK CARRIER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book 1").unwrap(), "missing {}; on screen: {:?}", "text:said:book 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RC_BOOK".into(), "QV0S0".into()), ("RC_LABEL".into(), "QV1S0".into()), ("RC_PICKED".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rate_compare_table().carriers(vec!["NORDPOST".into(), "FJORDEX".into()]).features(vec!["PRICE".into()]).values(vec![vec!["$12".into(), "$15".into()]]).best("NORDPOST").on_book(move |i: &u32| said.set(format!("book {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rate_compare_table().carriers(vec!["NORDPOST".into(), "FJORDEX".into()]).features(vec!["PRICE".into()]).values(vec![vec!["$12".into(), "$15".into()]]).best("NORDPOST").on_book(move |i: &u32| said.set(format!("book {i}").into()))))
}

#[test]
fn rate_compare_table_overrides_copy() {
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
