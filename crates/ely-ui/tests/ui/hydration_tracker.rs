//! 0920 HydrationTracker: generated from compose; renders and answers its checks.

use ely_nsh_medical::{hydration_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hydration_tracker().drunk(500.0).goal(2000.0).sizes(vec![250.0])))
}

#[test]
fn hydration_tracker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Intake today 500 mL").unwrap(), "missing {}; on screen: {:?}", "label:Intake today 500 mL", app.screen().texts());
    app.press("text:/250/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Intake today 750 mL").unwrap(), "missing {}; on screen: {:?}", "label:Intake today 750 mL", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HY_ADD".into(), "QV0S0".into()), ("HY_CUP".into(), "QV1S0 {n}".into()), ("HY_GOAL".into(), "QV2S0 {n}".into()), ("HY_LEVEL".into(), "QV3S0".into()), ("HY_ML".into(), "QV4S0".into()), ("HY_READOUT".into(), "QV5S0 {value}".into()), ("HY_TITLE".into(), "QV6S0".into()), ("HY_TOTAL".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hydration_tracker().drunk(500.0).goal(2000.0).sizes(vec![250.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hydration_tracker().drunk(500.0).goal(2000.0).sizes(vec![250.0])))
}

#[test]
fn hydration_tracker_overrides_copy() {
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
