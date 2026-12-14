//! 2531 ReasoningCollapse: generated from compose; renders and answers its checks.

use ely_nsh_ai::{reasoning_collapse};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reasoning_collapse().summary("Compared two fares").steps(vec!["Read the fare table".into()]).seconds(12.0).expanded(true))))
}

#[test]
fn reasoning_collapse_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Read the fare table$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Read the fare table$/i", app.screen().texts());
    assert!(app.screen().matches("text:Compared two fares").unwrap(), "missing {}; on screen: {:?}", "text:Compared two fares", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RC_COLLAPSE".into(), "QV0S0 {name}".into()), ("RC_EMPTY".into(), "QV1S0".into()), ("RC_EXPAND".into(), "QV2S0 {name}".into()), ("RC_STEPS".into(), "QV3S0".into()), ("RC_TITLE".into(), "QV4S0 {s}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_ai::copy::register();
    ely_nsh_base::copy::set("ai", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reasoning_collapse().summary("Compared two fares").steps(vec!["Read the fare table".into()]).seconds(12.0).expanded(true))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_ai::copy::register(); ely_nsh_base::copy::set("ai", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reasoning_collapse().summary("Compared two fares").steps(vec!["Read the fare table".into()]).seconds(12.0).expanded(true))))
}

#[test]
fn reasoning_collapse_overrides_copy() {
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
