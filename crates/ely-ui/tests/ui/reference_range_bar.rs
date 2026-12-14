//! 0877 ReferenceRangeBar: generated from compose; renders and answers its checks.

use ely_nsh_medical::{reference_range_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reference_range_bar().value(5.9).low(3.5).high(5.0).min(2.0).max(7.0).unit("mmol/L")))
}

#[test]
fn reference_range_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Measured value 5.9 mmol/L").unwrap(), "missing {}; on screen: {:?}", "label:Measured value 5.9 mmol/L", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RB_ENDS".into(), "QV0S0 | QV0S1".into()), ("RB_FORMAT".into(), "QV1S0 {value}".into()), ("RB_HERE".into(), "QV2S0".into()), ("RB_RANGE".into(), "QV3S0".into()), ("RB_RESULT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reference_range_bar().value(5.9).low(3.5).high(5.0).min(2.0).max(7.0).unit("mmol/L")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(reference_range_bar().value(5.9).low(3.5).high(5.0).min(2.0).max(7.0).unit("mmol/L")))
}

#[test]
fn reference_range_bar_overrides_copy() {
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
