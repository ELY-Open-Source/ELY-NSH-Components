//! 0477 TransactionList: generated from compose; renders and answers its checks.

use ely_nsh_banking::{transaction_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transaction_list().rows(vec![vec!["APR 2".into(), "Coffee".into(), "-4.50".into()], vec!["APR 1".into(), "Rent".into(), "-900.00".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn transaction_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Rent · -900.00").unwrap(), "missing {}; on screen: {:?}", "text:Rent · -900.00", app.screen().texts());
    app.press("text:Rent · -900.00").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 1").unwrap(), "missing {}; on screen: {:?}", "text:said:open 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TL_CLEAR".into(), "QV0S0".into()), ("TL_LABEL".into(), "QV1S0".into()), ("TL_PLACEHOLDER".into(), "QV2S0".into()), ("TL_ROW".into(), "QV3S0 {merchant} {amount}".into()), ("TL_SEARCH".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transaction_list().rows(vec![vec!["APR 2".into(), "Coffee".into(), "-4.50".into()], vec!["APR 1".into(), "Rent".into(), "-900.00".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transaction_list().rows(vec![vec!["APR 2".into(), "Coffee".into(), "-4.50".into()], vec!["APR 1".into(), "Rent".into(), "-900.00".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn transaction_list_overrides_copy() {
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
