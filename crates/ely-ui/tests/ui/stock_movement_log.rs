//! 0755 StockMovementLog: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{stock_movement_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_movement_log().actors(vec!["ANA".into()]).actions(vec!["LP-1 × 4 DOCK 2 → A-01".into()]).kinds(vec!["x".into()]).times(vec!["09:10".into()])))
}

#[test]
fn stock_movement_log_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LP-1 × 4 DOCK 2 → A-01").unwrap(), "missing {}; on screen: {:?}", "text:LP-1 × 4 DOCK 2 → A-01", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ML_COUNTS".into(), "QV0S0".into()), ("ML_LABEL".into(), "QV1S0".into()), ("ML_WORDS".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3 | QV2S4 | QV2S5".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_movement_log().actors(vec!["ANA".into()]).actions(vec!["LP-1 × 4 DOCK 2 → A-01".into()]).kinds(vec!["x".into()]).times(vec!["09:10".into()])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_movement_log().actors(vec!["ANA".into()]).actions(vec!["LP-1 × 4 DOCK 2 → A-01".into()]).kinds(vec!["x".into()]).times(vec!["09:10".into()])))
}

#[test]
fn stock_movement_log_overrides_copy() {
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
