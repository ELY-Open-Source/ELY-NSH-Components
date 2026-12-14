//! 2305 LineFlowMap: generated from compose; renders and answers its checks.

use ely_nsh_energy::{line_flow_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_flow_map().buses(vec!["A".into(), "B".into()]).flows(vec![vec![0.0, 1.0, 420.0]]).limits(vec![400.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn line_flow_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Thermal overload Overloaded/i").unwrap(), "missing {}; on screen: {:?}", "label:/Thermal overload Overloaded/i", app.screen().texts());
    app.press("text:105%").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LM_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("LM_EMPTY".into(), "QV1S0".into()), ("LM_LINES".into(), "QV2S0".into()), ("LM_MW".into(), "QV3S0".into()), ("LM_NO".into(), "QV4S0".into()), ("LM_OVERLOAD".into(), "QV5S0".into()), ("LM_SORT".into(), "QV6S0 {column}".into()), ("LM_TITLE".into(), "QV7S0".into()), ("LM_TO".into(), "QV8S0".into()), ("LM_YES".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_flow_map().buses(vec!["A".into(), "B".into()]).flows(vec![vec![0.0, 1.0, 420.0]]).limits(vec![400.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(line_flow_map().buses(vec!["A".into(), "B".into()]).flows(vec![vec![0.0, 1.0, 420.0]]).limits(vec![400.0]).on_open(move |i: &u32| said.set(format!("open {i}").into())))))
}

#[test]
fn line_flow_map_overrides_copy() {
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
