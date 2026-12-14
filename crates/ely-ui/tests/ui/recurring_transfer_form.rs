//! 0500 RecurringTransferForm: generated from compose; renders and answers its checks.

use ely_nsh_banking::{recurring_transfer_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(recurring_transfer_form().payees(vec!["ANA".into()])))
}

#[test]
fn recurring_transfer_form_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Select payee").unwrap(), "missing {}; on screen: {:?}", "text:Select payee", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RF_AMOUNT".into(), "QV0S0".into()), ("RF_EVERIES".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("RF_EVERY".into(), "QV2S0".into()), ("RF_EVERY_HINTS".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("RF_KEYS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("RF_MISSING".into(), "QV5S0".into()), ("RF_MONTHS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 | QV6S5 | QV6S6 | QV6S7 | QV6S8 | QV6S9 | QV6S10 | QV6S11".into()), ("RF_PAYEE".into(), "QV7S0".into()), ("RF_PAYEE_PICK".into(), "QV8S0".into()), ("RF_SET".into(), "QV9S0".into()), ("RF_START".into(), "QV10S0".into()), ("RF_TIMES".into(), "QV11S0".into()), ("RF_TITLE".into(), "QV12S0".into()), ("RF_WEEKDAYS".into(), "QV13S0 | QV13S1 | QV13S2 | QV13S3 | QV13S4 | QV13S5 | QV13S6".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(recurring_transfer_form().payees(vec!["ANA".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(recurring_transfer_form().payees(vec!["ANA".into()])))
}

#[test]
fn recurring_transfer_form_overrides_copy() {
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
