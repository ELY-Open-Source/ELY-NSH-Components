//! 0654 RefundSummary: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{refund_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_summary().amounts(vec![49.0, 6.0, 5.0]).stage(1).method("VISA 4821").currency("USD")))
}

#[test]
fn refund_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total refund 50.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Total refund 50.00 USD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RF_BREAKDOWN".into(), "QV0S0".into()), ("RF_DONE".into(), "QV1S0".into()), ("RF_NEXT".into(), "QV2S0".into()), ("RF_NOW".into(), "QV3S0".into()), ("RF_STAGES".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("RF_STEP".into(), "QV5S0 {n} {total} {name} {state}".into()), ("RF_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("RF_TITLE".into(), "QV7S0".into()), ("RF_TO".into(), "QV8S0 {method}".into()), ("RF_TOTAL".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_summary().amounts(vec![49.0, 6.0, 5.0]).stage(1).method("VISA 4821").currency("USD")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_summary().amounts(vec![49.0, 6.0, 5.0]).stage(1).method("VISA 4821").currency("USD")))
}

#[test]
fn refund_summary_overrides_copy() {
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
