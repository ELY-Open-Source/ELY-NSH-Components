//! 1110 InvoiceTable: generated from compose; renders and answers its checks.

use ely_nsh_saas::{invoice_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(invoice_table().numbers(vec!["INV-001".into(), "INV-002".into()]).amounts(vec![120.0, 80.0]).statuses(vec![0, 2]).currency("USD").on_download(move |i: &u32| said.set(format!("get {i}").into())))))
}

#[test]
fn invoice_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/80\\.00/").unwrap(), "missing {}; on screen: {:?}", "text:/80\\.00/", app.screen().texts());
    app.press("text:OVERDUE").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:INV-002").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:get 1").unwrap(), "missing {}; on screen: {:?}", "text:said:get 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IT_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("IT_EMPTY".into(), "QV1S0".into()), ("IT_FILTER".into(), "QV2S0".into()), ("IT_LABEL".into(), "QV3S0".into()), ("IT_OWED".into(), "QV4S0".into()), ("IT_SORT".into(), "QV5S0 {column}".into()), ("IT_STATUSES".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(invoice_table().numbers(vec!["INV-001".into(), "INV-002".into()]).amounts(vec![120.0, 80.0]).statuses(vec![0, 2]).currency("USD").on_download(move |i: &u32| said.set(format!("get {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(invoice_table().numbers(vec!["INV-001".into(), "INV-002".into()]).amounts(vec![120.0, 80.0]).statuses(vec![0, 2]).currency("USD").on_download(move |i: &u32| said.set(format!("get {i}").into())))))
}

#[test]
fn invoice_table_overrides_copy() {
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
