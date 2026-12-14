//! 0536 InvoicePaymentForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{invoice_payment_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_payment_form().invoice(vec!["INV-204".into()]).due(320.0)))
}

#[test]
fn invoice_payment_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:INV-204").unwrap(), "missing {}; on screen: {:?}", "text:INV-204", app.screen().texts());
    assert!(app.screen().matches("text:PAY FROM").unwrap(), "missing {}; on screen: {:?}", "text:PAY FROM", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IN_ACCOUNT".into(), "QV0S0".into()), ("IN_ACCOUNT_PICK".into(), "QV1S0".into()), ("IN_AMOUNT".into(), "QV2S0".into()), ("IN_AMOUNT_HINT".into(), "QV3S0".into()), ("IN_AMOUNT_WRONG".into(), "QV4S0".into()), ("IN_DATE".into(), "QV5S0".into()), ("IN_INVOICE".into(), "QV6S0".into()), ("IN_KEYS".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("IN_MISSING".into(), "QV8S0".into()), ("IN_MONTHS".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4 | QV9S5 | QV9S6 | QV9S7 | QV9S8 | QV9S9 | QV9S10 | QV9S11".into()), ("IN_PAY".into(), "QV10S0".into()), ("IN_TERMS".into(), "QV11S0 | QV11S1 | QV11S2".into()), ("IN_TITLE".into(), "QV12S0".into()), ("IN_WEEKDAYS".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3 | QV13S4 | QV13S5 | QV13S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_payment_form().invoice(vec!["INV-204".into()]).due(320.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invoice_payment_form().invoice(vec!["INV-204".into()]).due(320.0)))
}

#[test]
fn invoice_payment_form_overrides_copy() {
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
