//! 0417 GoalProgressCard: generated from compose; renders and answers its checks.

use ely_nsh_finance::{goal_progress_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(goal_progress_card().goal("HOUSE").saved(25.0).target(100.0).on_contribute(move || said.set("give".into()))))
}

#[test]
fn goal_progress_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOUSE").unwrap(), "missing {}; on screen: {:?}", "text:HOUSE", app.screen().texts());
    app.press("text:CONTRIBUTE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:give").unwrap(), "missing {}; on screen: {:?}", "text:said:give", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("GP_CONTRIBUTE".into(), "QV0S0".into()), ("GP_FORMAT".into(), "QV1S0 {value}".into()), ("GP_PLAN".into(), "QV2S0".into()), ("GP_PROGRESS".into(), "QV3S0".into()), ("GP_TERMS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("GP_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(goal_progress_card().goal("HOUSE").saved(25.0).target(100.0).on_contribute(move || said.set("give".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(goal_progress_card().goal("HOUSE").saved(25.0).target(100.0).on_contribute(move || said.set("give".into()))))
}

#[test]
fn goal_progress_card_overrides_copy() {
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
