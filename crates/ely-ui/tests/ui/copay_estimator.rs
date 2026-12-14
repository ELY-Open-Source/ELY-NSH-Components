//! 0827 CopayEstimator: generated from compose; renders and answers its checks.

use ely_nsh_medical::{copay_estimator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(copay_estimator().services(vec!["MRI".into(), "X-ray".into()]).prices(vec![1000.0, 200.0]).remaining(300.0).share(20.0).currency("NOK")))
}

#[test]
fn copay_estimator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated copay 440.00 NOK").unwrap(), "missing {}; on screen: {:?}", "label:Estimated copay 440.00 NOK", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CE_COINSURANCE".into(), "QV0S0".into()), ("CE_DEDUCTIBLE".into(), "QV1S0".into()), ("CE_SERVICE".into(), "QV2S0".into()), ("CE_TOTAL".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(copay_estimator().services(vec!["MRI".into(), "X-ray".into()]).prices(vec![1000.0, 200.0]).remaining(300.0).share(20.0).currency("NOK")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(copay_estimator().services(vec!["MRI".into(), "X-ray".into()]).prices(vec![1000.0, 200.0]).remaining(300.0).share(20.0).currency("NOK")))
}

#[test]
fn copay_estimator_overrides_copy() {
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
