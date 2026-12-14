//! 0802 FreightInvoiceTable: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{freight_invoice_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(freight_invoice_table().rows(vec![vec!["INV-1".into(), "NORDPOST".into(), "820.00".into(), "DEC 30".into(), "OPEN".into()]]).amounts(vec![820.0]).currency("EUR").on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn freight_invoice_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Selected total 820.00 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Selected total 820.00 EUR", app.screen().texts());
    app.press("text:INV-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FI_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4".into()), ("FI_ELLIPSIS".into(), "QV1S0".into()), ("FI_EMPTY".into(), "QV2S0".into()), ("FI_LABEL".into(), "QV3S0".into()), ("FI_NEXT".into(), "QV4S0".into()), ("FI_PAGE".into(), "QV5S0 {n}".into()), ("FI_PAGES".into(), "QV6S0".into()), ("FI_PREVIOUS".into(), "QV7S0".into()), ("FI_TOTAL".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(freight_invoice_table().rows(vec![vec!["INV-1".into(), "NORDPOST".into(), "820.00".into(), "DEC 30".into(), "OPEN".into()]]).amounts(vec![820.0]).currency("EUR").on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(freight_invoice_table().rows(vec![vec!["INV-1".into(), "NORDPOST".into(), "820.00".into(), "DEC 30".into(), "OPEN".into()]]).amounts(vec![820.0]).currency("EUR").on_open(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn freight_invoice_table_overrides_copy() {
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
