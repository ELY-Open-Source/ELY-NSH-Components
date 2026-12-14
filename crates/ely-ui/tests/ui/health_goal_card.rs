//! 0828 HealthGoalCard: generated from compose; renders and answers its checks.

use ely_nsh_medical::{health_goal_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(health_goal_card().goal("Walk").value(6000.0).target(8000.0).unit("steps").streak(4).on_log(move || said.set("log".into()))))
}

#[test]
fn health_goal_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LOG PROGRESS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:log").unwrap(), "missing {}; on screen: {:?}", "text:said:log", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HG_LOG".into(), "QV0S0".into()), ("HG_PERCENT".into(), "QV1S0 {value}".into()), ("HG_RING".into(), "QV2S0".into()), ("HG_STREAK".into(), "QV3S0 {n}".into()), ("HG_TARGET".into(), "QV4S0".into()), ("HG_TODAY".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(health_goal_card().goal("Walk").value(6000.0).target(8000.0).unit("steps").streak(4).on_log(move || said.set("log".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(health_goal_card().goal("Walk").value(6000.0).target(8000.0).unit("steps").streak(4).on_log(move || said.set("log".into()))))
}

#[test]
fn health_goal_card_overrides_copy() {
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
