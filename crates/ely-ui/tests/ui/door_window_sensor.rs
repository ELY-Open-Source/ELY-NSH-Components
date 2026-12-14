//! 1548 DoorWindowSensor: generated from compose; renders and answers its checks.

use ely_nsh_home::{door_window_sensor};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(door_window_sensor().name("Patio door").open(true).battery(0.6))))
}

#[test]
fn door_window_sensor_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/patio door/i").unwrap(), "missing {}; on screen: {:?}", "label:/patio door/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("DW_BATTERY".into(), "QV0S0".into()), ("DW_BATTERY_WORDS".into(), "QV1S0 | QV1S1 | QV1S2 {value}".into()), ("DW_OPEN".into(), "QV2S0".into()), ("DW_SHUT".into(), "QV3S0".into()), ("DW_SINCE".into(), "QV4S0".into()), ("DW_UNITS".into(), "QV5S0 | QV5S1 {n} | QV5S2 {n} | QV5S3 {n} | QV5S4 {n}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_home::copy::register();
    ely_nsh_base::copy::set("home", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(door_window_sensor().name("Patio door").open(true).battery(0.6))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_home::copy::register(); ely_nsh_base::copy::set("home", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(door_window_sensor().name("Patio door").open(true).battery(0.6))))
}

#[test]
fn door_window_sensor_overrides_copy() {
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
