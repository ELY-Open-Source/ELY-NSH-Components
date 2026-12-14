//! 2452 IncidentMapGov: generated from compose; renders and answers its checks.

use ely_nsh_gov::{incident_map_gov};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_map_gov().kinds(vec!["Fire".into()]).points(vec![vec![0.0, 1.0, 2.0, 3.0]]).rows(vec![vec!["Warehouse fire".into(), "Dock 4".into()]]).on_select(move |i: &u32| said.set(format!("incident {i}").into())))))
}

#[test]
fn incident_map_gov_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Warehouse fire$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:incident 0").unwrap(), "missing {}; on screen: {:?}", "text:said:incident 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IM_COLUMNS".into(), "QV0S0 | QV0S1 | QV0S2 | QV0S3".into()), ("IM_HIDDEN".into(), "QV1S0".into()), ("IM_LEGEND".into(), "QV2S0".into()), ("IM_MAP".into(), "QV3S0".into()), ("IM_NONE".into(), "QV4S0".into()), ("IM_SORT".into(), "QV5S0 {column}".into()), ("IM_TABLE".into(), "QV6S0".into()), ("IM_UNITS".into(), "QV7S0 | QV7S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_map_gov().kinds(vec!["Fire".into()]).points(vec![vec![0.0, 1.0, 2.0, 3.0]]).rows(vec![vec!["Warehouse fire".into(), "Dock 4".into()]]).on_select(move |i: &u32| said.set(format!("incident {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(incident_map_gov().kinds(vec!["Fire".into()]).points(vec![vec![0.0, 1.0, 2.0, 3.0]]).rows(vec![vec!["Warehouse fire".into(), "Dock 4".into()]]).on_select(move |i: &u32| said.set(format!("incident {i}").into())))))
}

#[test]
fn incident_map_gov_overrides_copy() {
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
