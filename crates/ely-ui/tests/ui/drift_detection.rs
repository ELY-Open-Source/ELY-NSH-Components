//! 2638 DriftDetection: generated from compose; renders and answers its checks.

use ely_nsh_ai::{drift_detection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drift_detection().score(0.4).limit(0.25).groups(vec!["Length".into()]).values(vec![vec![10.0, 20.0, 30.0]]))))
}

#[test]
fn drift_detection_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Drift status Drifted/i").unwrap(), "missing {}; on screen: {:?}", "label:/Drift status Drifted/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DD_DRIFT".into(), "QV0S0".into()), ("DD_ENDS".into(), "QV1S0 | QV1S1".into()), ("DD_SCORE".into(), "QV2S0".into()), ("DD_SPREAD".into(), "QV3S0".into()), ("DD_STABLE".into(), "QV4S0".into()), ("DD_STATE".into(), "QV5S0".into()), ("DD_UNIT".into(), "QV6S0".into()), ("DD_VALUE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drift_detection().score(0.4).limit(0.25).groups(vec!["Length".into()]).values(vec![vec![10.0, 20.0, 30.0]]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(drift_detection().score(0.4).limit(0.25).groups(vec!["Length".into()]).values(vec![vec![10.0, 20.0, 30.0]]))))
}

#[test]
fn drift_detection_overrides_copy() {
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
