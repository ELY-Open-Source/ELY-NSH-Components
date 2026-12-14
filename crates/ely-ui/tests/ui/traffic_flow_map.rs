//! 2470 TrafficFlowMap: generated from compose; renders and answers its checks.

use ely_nsh_gov::{traffic_flow_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_flow_map().points(vec![vec![1.0, 1.0]]).speeds(vec![18.0]).volumes(vec![900.0]).on_measure(move |i: &u32| said.set(format!("measure {i}").into())))))
}

#[test]
fn traffic_flow_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VOLUME").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:measure 1").unwrap(), "missing {}; on screen: {:?}", "text:said:measure 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TF_BANDS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("TF_HIDDEN".into(), "QV1S0".into()), ("TF_LEGEND".into(), "QV2S0".into()), ("TF_MAP".into(), "QV3S0".into()), ("TF_MEASURE".into(), "QV4S0".into()), ("TF_MEASURES".into(), "QV5S0 | QV5S1".into()), ("TF_UNITS".into(), "QV6S0 | QV6S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_flow_map().points(vec![vec![1.0, 1.0]]).speeds(vec![18.0]).volumes(vec![900.0]).on_measure(move |i: &u32| said.set(format!("measure {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(traffic_flow_map().points(vec![vec![1.0, 1.0]]).speeds(vec![18.0]).volumes(vec![900.0]).on_measure(move |i: &u32| said.set(format!("measure {i}").into())))))
}

#[test]
fn traffic_flow_map_overrides_copy() {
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
