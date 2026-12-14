//! 2440 IotSensorMap: generated from compose; renders and answers its checks.

use ely_nsh_gov::{iot_sensor_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(iot_sensor_map().kinds(vec!["Water".into(), "Air".into()]).points(vec![vec![0.0, 1.0, 1.0, 2.0]]).counts(vec!["412".into(), "9".into(), "3".into()]).on_show(move |v: &Vec<String>| said.set(format!("show {}", v.len()).into())))))
}

#[test]
fn iot_sensor_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^412$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^412$/i", app.screen().texts());
    app.press("text:/^Air$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:show 1").unwrap(), "missing {}; on screen: {:?}", "text:said:show 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IS_HEALTH".into(), "QV0S0".into()), ("IS_KINDS".into(), "QV1S0".into()), ("IS_MAP".into(), "QV2S0".into()), ("IS_STATES".into(), "QV3S0 | QV3S1 | QV3S2".into()), ("IS_UNITS".into(), "QV4S0 | QV4S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(iot_sensor_map().kinds(vec!["Water".into(), "Air".into()]).points(vec![vec![0.0, 1.0, 1.0, 2.0]]).counts(vec!["412".into(), "9".into(), "3".into()]).on_show(move |v: &Vec<String>| said.set(format!("show {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(iot_sensor_map().kinds(vec!["Water".into(), "Air".into()]).points(vec![vec![0.0, 1.0, 1.0, 2.0]]).counts(vec!["412".into(), "9".into(), "3".into()]).on_show(move |v: &Vec<String>| said.set(format!("show {}", v.len()).into())))))
}

#[test]
fn iot_sensor_map_overrides_copy() {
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
