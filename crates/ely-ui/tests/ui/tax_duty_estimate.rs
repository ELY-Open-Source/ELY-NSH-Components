//! 0645 TaxDutyEstimate: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{tax_duty_estimate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_duty_estimate().countries(vec!["NORWAY".into()]).rates(vec![vec![0.1, 0.25, 5.0]]).goods(100.0).currency("USD")))
}

#[test]
fn tax_duty_estimate_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated total 142.50 USD").unwrap(), "missing {}; on screen: {:?}", "label:Estimated total 142.50 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TD_BREAKDOWN".into(), "QV0S0".into()), ("TD_CHECKED".into(), "QV1S0 {item}".into()), ("TD_COUNTRY".into(), "QV2S0".into()), ("TD_NOTE".into(), "QV3S0".into()), ("TD_TERMS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("TD_TITLE".into(), "QV5S0".into()), ("TD_TOTAL".into(), "QV6S0".into()), ("TD_TRIGGER".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_duty_estimate().countries(vec!["NORWAY".into()]).rates(vec![vec![0.1, 0.25, 5.0]]).goods(100.0).currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tax_duty_estimate().countries(vec!["NORWAY".into()]).rates(vec![vec![0.1, 0.25, 5.0]]).goods(100.0).currency("USD")))
}

#[test]
fn tax_duty_estimate_overrides_copy() {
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
