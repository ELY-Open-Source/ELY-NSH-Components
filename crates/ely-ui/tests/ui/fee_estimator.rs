//! 0394 FeeEstimator: generated from compose; renders and answers its checks.

use ely_nsh_finance::{fee_estimator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fee_estimator().rates(vec![vec![5.0, 1.0, 10.0]]).notional(10000.0)))
}

#[test]
fn fee_estimator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:16.00").unwrap(), "missing {}; on screen: {:?}", "text:16.00", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FE_BREAKDOWN".into(), "QV0S0".into()), ("FE_MARKET".into(), "QV1S0".into()), ("FE_MARKETS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("FE_NOTIONAL".into(), "QV3S0".into()), ("FE_TERMS".into(), "QV4S0 | QV4S1 | QV4S2 | QV4S3".into()), ("FE_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fee_estimator().rates(vec![vec![5.0, 1.0, 10.0]]).notional(10000.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fee_estimator().rates(vec![vec![5.0, 1.0, 10.0]]).notional(10000.0)))
}

#[test]
fn fee_estimator_overrides_copy() {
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
