//! 0424 ValuationMetrics: generated from compose; renders and answers its checks.

use ely_nsh_finance::{valuation_metrics};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(valuation_metrics().company(vec![0.5; 6]).sector(vec![0.4; 6]).figures(vec!["29.4x".into()])))
}

#[test]
fn valuation_metrics_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:29.4x").unwrap(), "missing {}; on screen: {:?}", "text:29.4x", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VM_AXES".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3 | QV0S4 | QV0S5".into()), ("VM_MULTIPLES".into(), "QV1S0".into()), ("VM_SERIES".into(), "QV2S0 | QV2S1".into()), ("VM_TITLE".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(valuation_metrics().company(vec![0.5; 6]).sector(vec![0.4; 6]).figures(vec!["29.4x".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(valuation_metrics().company(vec![0.5; 6]).sector(vec![0.4; 6]).figures(vec!["29.4x".into()])))
}

#[test]
fn valuation_metrics_overrides_copy() {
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
