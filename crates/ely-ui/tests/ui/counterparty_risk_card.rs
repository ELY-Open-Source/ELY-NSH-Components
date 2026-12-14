//! 0452 CounterpartyRiskCard: generated from compose; renders and answers its checks.

use ely_nsh_finance::{counterparty_risk_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(counterparty_risk_card().name("BANK A").score(72.0).terms(vec!["A+".into()])))
}

#[test]
fn counterparty_risk_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BANK A").unwrap(), "missing {}; on screen: {:?}", "text:BANK A", app.screen().texts());
    assert!(app.screen().matches("text:A+").unwrap(), "missing {}; on screen: {:?}", "text:A+", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_BP".into(), "QV0S0".into()), ("CR_MARKS".into(), "QV1S0 | QV1S1".into()), ("CR_SCORE".into(), "QV2S0".into()), ("CR_SPREAD".into(), "QV3S0".into()), ("CR_TERMS".into(), "QV4S0".into()), ("CR_TERM_NAMES".into(), "QV5S0 | QV5S1 | QV5S2 | QV5S3".into()), ("CR_TITLE".into(), "QV6S0".into()), ("CR_UNIT".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(counterparty_risk_card().name("BANK A").score(72.0).terms(vec!["A+".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(counterparty_risk_card().name("BANK A").score(72.0).terms(vec!["A+".into()])))
}

#[test]
fn counterparty_risk_card_overrides_copy() {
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
