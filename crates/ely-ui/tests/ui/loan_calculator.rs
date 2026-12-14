//! 0551 LoanCalculator: generated from compose; renders and answers its checks.

use ely_nsh_banking::{loan_calculator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loan_calculator().amount(1200.0).term(12.0).rate(0.0).currency("USD")))
}

#[test]
fn loan_calculator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated monthly 100.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Estimated monthly 100.00 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LC_AMOUNT".into(), "QV0S0".into()), ("LC_AMOUNT_VALUE".into(), "QV1S0 {value}".into()), ("LC_APPLY".into(), "QV2S0".into()), ("LC_MONTHLY".into(), "QV3S0".into()), ("LC_PARTS".into(), "QV4S0 | QV4S1".into()), ("LC_RATE".into(), "QV5S0".into()), ("LC_SPLIT".into(), "QV6S0".into()), ("LC_TERM".into(), "QV7S0".into()), ("LC_TERM_VALUE".into(), "QV8S0 {value}".into()), ("LC_TITLE".into(), "QV9S0".into()), ("LC_TOTAL".into(), "QV10S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loan_calculator().amount(1200.0).term(12.0).rate(0.0).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(loan_calculator().amount(1200.0).term(12.0).rate(0.0).currency("USD")))
}

#[test]
fn loan_calculator_overrides_copy() {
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
