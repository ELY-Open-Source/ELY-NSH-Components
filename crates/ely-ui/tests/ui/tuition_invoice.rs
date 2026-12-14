//! 1010 TuitionInvoice: generated from compose; renders and answers its checks.

use ely_nsh_education::{tuition_invoice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tuition_invoice().balance("$4,200.00").on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn tuition_invoice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$4,200.00").unwrap(), "missing {}; on screen: {:?}", "text:$4,200.00", app.screen().texts());
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 0").unwrap(), "missing {}; on screen: {:?}", "text:said:key 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TI_ACTIONS".into(), "QV0S0".into()), ("TI_BALANCE".into(), "QV1S0".into()), ("TI_CHARGES".into(), "QV2S0".into()), ("TI_COLUMNS".into(), "QV3S0 | QV3S1".into()), ("TI_EMPTY".into(), "QV4S0".into()), ("TI_KEYS".into(), "QV5S0 | QV5S1".into()), ("TI_LATER".into(), "QV6S0".into()), ("TI_NEXT".into(), "QV7S0".into()), ("TI_PAID".into(), "QV8S0".into()), ("TI_PERIOD".into(), "QV9S0".into()), ("TI_SORT".into(), "QV10S0 {column}".into()), ("TI_STEP".into(), "QV11S0 {n} {total} {name} {state}".into()), ("TI_TERMS".into(), "QV12S0 | QV12S1 | QV12S2 | QV12S3".into()), ("TI_TITLE".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tuition_invoice().balance("$4,200.00").on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tuition_invoice().balance("$4,200.00").on_action(move |i: &u32| said.set(format!("key {i}").into()))))
}

#[test]
fn tuition_invoice_overrides_copy() {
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
