//! 0946 InteractiveSimulation: generated from compose; renders and answers its checks.

use ely_nsh_education::{interactive_simulation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interactive_simulation().angle(45.0).speed(20.0)))
}

#[test]
fn interactive_simulation_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:40.8 M").unwrap(), "missing {}; on screen: {:?}", "text:40.8 M", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IS_ANGLE".into(), "QV0S0".into()), ("IS_DEGREES".into(), "QV1S0 {value}".into()), ("IS_FACTS".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("IS_MPS".into(), "QV3S0 {value}".into()), ("IS_PATH".into(), "QV4S0".into()), ("IS_RESULTS".into(), "QV5S0".into()), ("IS_SERIES".into(), "QV6S0".into()), ("IS_SPEED".into(), "QV7S0".into()), ("IS_UNIT".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_education::copy::register();
    ely_nsh_base::copy::set("education", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interactive_simulation().angle(45.0).speed(20.0)))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_education::copy::register(); ely_nsh_base::copy::set("education", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(interactive_simulation().angle(45.0).speed(20.0)))
}

#[test]
fn interactive_simulation_overrides_copy() {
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
