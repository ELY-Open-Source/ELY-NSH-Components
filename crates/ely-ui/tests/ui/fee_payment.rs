//! 2423 FeePayment: generated from compose; renders and answers its checks.

use ely_nsh_gov::{fee_payment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fee_payment().reference("FEE-88213").items(vec![vec!["Licence fee".into(), "120.00".into()]]).total(120.0).on_pay(move |i: &u32| said.set(format!("pay {i}").into())))))
}

#[test]
fn fee_payment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Licence fee$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Licence fee$/i", app.screen().texts());
    app.press("text:QR PAY").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:PAY FEE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pay 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FP_CARD".into(), "QV0S0".into()), ("FP_CARD_ERRORS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("FP_CARD_LABELS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("FP_COLUMNS".into(), "QV3S0 | QV3S1".into()), ("FP_EMPTY".into(), "QV4S0".into()), ("FP_ITEMS".into(), "QV5S0".into()), ("FP_METHOD".into(), "QV6S0".into()), ("FP_METHODS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("FP_NOTES".into(), "QV8S0 | QV8S1".into()), ("FP_PAY".into(), "QV9S0".into()), ("FP_SORT".into(), "QV10S0 {column}".into()), ("FP_TITLE".into(), "QV11S0".into()), ("FP_TOTAL".into(), "QV12S0".into()), ("FP_UNIT".into(), "QV13S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fee_payment().reference("FEE-88213").items(vec![vec!["Licence fee".into(), "120.00".into()]]).total(120.0).on_pay(move |i: &u32| said.set(format!("pay {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fee_payment().reference("FEE-88213").items(vec![vec!["Licence fee".into(), "120.00".into()]]).total(120.0).on_pay(move |i: &u32| said.set(format!("pay {i}").into())))))
}

#[test]
fn fee_payment_overrides_copy() {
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
