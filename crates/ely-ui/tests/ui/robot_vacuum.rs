//! 1514 RobotVacuum: generated from compose; renders and answers its checks.

use ely_nsh_home::{robot_vacuum};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(robot_vacuum().running(true).progress(35.0).on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[test]
fn robot_vacuum_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DOCK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:act 2").unwrap(), "missing {}; on screen: {:?}", "text:said:act 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("RV_ACTIONS".into(), "QV0S0".into()), ("RV_CLEANING".into(), "QV1S0".into()), ("RV_DONE".into(), "QV2S0".into()), ("RV_IDLE".into(), "QV3S0".into()), ("RV_KEYS".into(), "QV4S0 | QV4S1 | QV4S2".into()), ("RV_LEVELS".into(), "QV5S0 | QV5S1 | QV5S2".into()), ("RV_PERCENT".into(), "QV6S0 {value}".into()), ("RV_STATE".into(), "QV7S0".into()), ("RV_SUCTION".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(robot_vacuum().running(true).progress(35.0).on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(robot_vacuum().running(true).progress(35.0).on_act(move |k: &u32| said.set(format!("act {k}").into())))))
}

#[test]
fn robot_vacuum_overrides_copy() {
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
