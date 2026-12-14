//! 0532 CheckoutPaymentSheet: generated from compose; renders and answers its checks.

use ely_nsh_banking::{checkout_payment_sheet};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(checkout_payment_sheet().open(true).lines(vec!["$40.00".into()]).methods(vec!["VISA 4821".into()]).on_pay(move |i: &u32| said.set(format!("pay {i}").into()))))
}

#[test]
fn checkout_payment_sheet_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$40.00").unwrap(), "missing {}; on screen: {:?}", "text:$40.00", app.screen().texts());
    app.press("text:PAY NOW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pay 0").unwrap(), "missing {}; on screen: {:?}", "text:said:pay 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CK_CLOSE".into(), "QV0S0".into()), ("CK_GRAB".into(), "QV1S0".into()), ("CK_LINES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("CK_METHOD".into(), "QV3S0".into()), ("CK_ORDER".into(), "QV4S0".into()), ("CK_PAY".into(), "QV5S0".into()), ("CK_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(checkout_payment_sheet().open(true).lines(vec!["$40.00".into()]).methods(vec!["VISA 4821".into()]).on_pay(move |i: &u32| said.set(format!("pay {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(checkout_payment_sheet().open(true).lines(vec!["$40.00".into()]).methods(vec!["VISA 4821".into()]).on_pay(move |i: &u32| said.set(format!("pay {i}").into()))))
}

#[test]
fn checkout_payment_sheet_overrides_copy() {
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
