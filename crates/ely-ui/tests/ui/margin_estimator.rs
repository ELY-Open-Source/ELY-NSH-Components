//! 0393 MarginEstimator: generated from compose; renders and answers its checks.

use ely_nsh_finance::{margin_estimator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(margin_estimator().price(100.0).equity(100000.0).used(0.0)))
}

#[test]
fn margin_estimator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2500.00").unwrap(), "missing {}; on screen: {:?}", "text:2500.00", app.screen().texts());
    assert!(app.screen().matches("label:Leverage ratio").unwrap(), "missing {}; on screen: {:?}", "label:Leverage ratio", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ME_LEVERAGE".into(), "QV0S0".into()), ("ME_LEVERAGES".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3 | QV1S4".into()), ("ME_MARKS".into(), "QV2S0 | QV2S1".into()), ("ME_PRICE".into(), "QV3S0".into()), ("ME_QTY".into(), "QV4S0".into()), ("ME_REQUIREMENTS".into(), "QV5S0".into()), ("ME_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("ME_TITLE".into(), "QV7S0".into()), ("ME_UNIT".into(), "QV8S0".into()), ("ME_USE".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(margin_estimator().price(100.0).equity(100000.0).used(0.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(margin_estimator().price(100.0).equity(100000.0).used(0.0)))
}

#[test]
fn margin_estimator_overrides_copy() {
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
