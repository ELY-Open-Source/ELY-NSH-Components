//! 0748 StockTransferForm: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{StockTransferFormEvent, stock_transfer_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_transfer_form().warehouses(vec!["OSLO DC".into(), "BERGEN".into()]).on_transfer(move |e: &StockTransferFormEvent| { let StockTransferFormEvent::Transfer(f, t, _, q) = e; said.set(format!("transfer {f} {t} {q}").into()) })))
}

#[test]
fn stock_transfer_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SUBMIT TRANSFER").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:transfer 0 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:transfer 0 1 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_CHECKED".into(), "QV0S0 {item}".into()), ("TF_DATE".into(), "QV1S0".into()), ("TF_FROM".into(), "QV2S0".into()), ("TF_KEYS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("TF_MONTHS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3 | QV4S4 | QV4S5 | QV4S6 | QV4S7 | QV4S8 | QV4S9 | QV4S10 | QV4S11".into()), ("TF_PICK".into(), "QV5S0".into()), ("TF_QTY".into(), "QV6S0".into()), ("TF_SAME".into(), "QV7S0".into()), ("TF_SAME_BODY".into(), "QV8S0".into()), ("TF_SEND".into(), "QV9S0".into()), ("TF_SKU".into(), "QV10S0".into()), ("TF_SKU_HINT".into(), "QV11S0".into()), ("TF_TITLE".into(), "QV12S0".into()), ("TF_TO".into(), "QV13S0".into()), ("TF_WEEKDAYS".into(), "QV14S0 | QV14S1 | QV14S2 | QV14S3 | QV14S4 | QV14S5 | QV14S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_transfer_form().warehouses(vec!["OSLO DC".into(), "BERGEN".into()]).on_transfer(move |e: &StockTransferFormEvent| { let StockTransferFormEvent::Transfer(f, t, _, q) = e; said.set(format!("transfer {f} {t} {q}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_transfer_form().warehouses(vec!["OSLO DC".into(), "BERGEN".into()]).on_transfer(move |e: &StockTransferFormEvent| { let StockTransferFormEvent::Transfer(f, t, _, q) = e; said.set(format!("transfer {f} {t} {q}").into()) })))
}

#[test]
fn stock_transfer_form_overrides_copy() {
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
