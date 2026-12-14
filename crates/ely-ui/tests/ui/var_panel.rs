//! 0438 VarPanel: generated from compose; renders and answers its checks.

use ely_nsh_finance::{var_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(var_panel().pnl((0..100).map(|i| i as f64 - 50.0).collect::<Vec<_>>()).bins(vec!["A".into(), "B".into()])))
}

#[test]
fn var_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated VaR 45").unwrap(), "missing {}; on screen: {:?}", "label:Estimated VaR 45", app.screen().texts());
    app.press("text:99%").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Estimated VaR 49").unwrap(), "missing {}; on screen: {:?}", "label:Estimated VaR 49", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("VR_CONFIDENCE".into(), "QV0S0".into()), ("VR_CONFIDENCES".into(), "QV1S0 | QV1S1".into()), ("VR_DISTRIBUTION".into(), "QV2S0".into()), ("VR_HORIZON".into(), "QV3S0".into()), ("VR_HORIZONS".into(), "QV4S0 | QV4S1".into()), ("VR_SERIES".into(), "QV5S0".into()), ("VR_TITLE".into(), "QV6S0".into()), ("VR_UNIT".into(), "QV7S0".into()), ("VR_VAR".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(var_panel().pnl((0..100).map(|i| i as f64 - 50.0).collect::<Vec<_>>()).bins(vec!["A".into(), "B".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(var_panel().pnl((0..100).map(|i| i as f64 - 50.0).collect::<Vec<_>>()).bins(vec!["A".into(), "B".into()])))
}

#[test]
fn var_panel_overrides_copy() {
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
