//! 2455 EvacuationRoutes: generated from compose; renders and answers its checks.

use ely_nsh_gov::{evacuation_routes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(evacuation_routes().routes(vec!["Route A".into(), "Route B".into()]).times(vec!["8 min".into(), "12 min".into()]).states(vec![0, 2]).turns(vec![vec!["Left on Elm".into()], vec!["Up the hill".into()]]).on_choose(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[test]
fn evacuation_routes_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Left on Elm$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Left on Elm$/i", app.screen().texts());
    app.press("text:/^Route B$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/^Up the hill$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Up the hill$/i", app.screen().texts());
    assert!(app.screen().matches("text:said:route 1").unwrap(), "missing {}; on screen: {:?}", "text:said:route 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("ER_NO_TURNS".into(), "QV0S0".into()), ("ER_ROUTES".into(), "QV1S0".into()), ("ER_STATES".into(), "QV2S0 | QV2S1 | QV2S2".into()), ("ER_TURNS".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(evacuation_routes().routes(vec!["Route A".into(), "Route B".into()]).times(vec!["8 min".into(), "12 min".into()]).states(vec![0, 2]).turns(vec![vec!["Left on Elm".into()], vec!["Up the hill".into()]]).on_choose(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(evacuation_routes().routes(vec!["Route A".into(), "Route B".into()]).times(vec!["8 min".into(), "12 min".into()]).states(vec![0, 2]).turns(vec![vec!["Left on Elm".into()], vec!["Up the hill".into()]]).on_choose(move |i: &u32| said.set(format!("route {i}").into())))))
}

#[test]
fn evacuation_routes_overrides_copy() {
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
