//! 0761 LoadPlanner: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{load_planner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(load_planner().orders(vec!["NS-1".into(), "NS-2".into()]).weights(vec![800.0, 900.0]).volumes(vec![4.0, 5.0]).capacity(vec![1000.0, 20.0])))
}

#[test]
fn load_planner_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NS-1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:CAPACITY EXCEEDED").unwrap(), "still shows {}; on screen: {:?}", "text:CAPACITY EXCEEDED", app.screen().texts());
    app.press("text:NS-2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:CAPACITY EXCEEDED").unwrap(), "missing {}; on screen: {:?}", "text:CAPACITY EXCEEDED", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LP_LOAD".into(), "QV0S0".into()), ("LP_ORDERS".into(), "QV1S0".into()), ("LP_OVER".into(), "QV2S0".into()), ("LP_OVER_BODY".into(), "QV3S0".into()), ("LP_SIZE".into(), "QV4S0 {kg} {m3}".into()), ("LP_VOLUME".into(), "QV5S0".into()), ("LP_WEIGHT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(load_planner().orders(vec!["NS-1".into(), "NS-2".into()]).weights(vec![800.0, 900.0]).volumes(vec![4.0, 5.0]).capacity(vec![1000.0, 20.0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(load_planner().orders(vec!["NS-1".into(), "NS-2".into()]).weights(vec![800.0, 900.0]).volumes(vec![4.0, 5.0]).capacity(vec![1000.0, 20.0])))
}

#[test]
fn load_planner_overrides_copy() {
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
