//! 0542 RefundStatusCard: generated from compose; renders and answers its checks.

use ely_nsh_banking::{refund_status_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_status_card().amount(42.0).currency("USD").value(1).expected("APR 18")))
}

#[test]
fn refund_status_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Refund amount 42.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Refund amount 42.00 USD", app.screen().texts());
    assert!(app.screen().matches("text:APR 18").unwrap(), "missing {}; on screen: {:?}", "text:APR 18", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RS_AMOUNT".into(), "QV0S0".into()), ("RS_DONE".into(), "QV1S0".into()), ("RS_NEXT".into(), "QV2S0".into()), ("RS_NOW".into(), "QV3S0".into()), ("RS_STEP".into(), "QV4S0 {n} {total} {name} {state}".into()), ("RS_STOPS".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("RS_TITLE".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_status_card().amount(42.0).currency("USD").value(1).expected("APR 18")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_status_card().amount(42.0).currency("USD").value(1).expected("APR 18")))
}

#[test]
fn refund_status_card_overrides_copy() {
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
