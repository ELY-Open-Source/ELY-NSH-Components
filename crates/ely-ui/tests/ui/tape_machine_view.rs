//! 1346 TapeMachineView: generated from compose; renders and answers its checks.

use ely_nsh_audio::{tape_machine_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tape_machine_view().position(30.0).length(1800.0).speeds(vec!["15 ips".into(), "30 ips".into()]).levels(vec![-3.0, -4.0]).on_speed(move |i: &u32| said.set(format!("speed {i}").into())))))
}

#[test]
fn tape_machine_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/30 ips/i").unwrap(), "missing {}; on screen: {:?}", "text:/30 ips/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TM_COUNTER".into(), "QV0S0".into()), ("TM_COUNTER_WORDS".into(), "QV1S0 | QV1S1 {value}".into()), ("TM_METERS".into(), "QV2S0".into()), ("TM_READOUT".into(), "QV3S0 {value}".into()), ("TM_REELS".into(), "QV4S0".into()), ("TM_SIDES".into(), "QV5S0 | QV5S1".into()), ("TM_WORDS".into(), "QV6S0 | QV6S1 | QV6S2 | QV6S3 | QV6S4 {time}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tape_machine_view().position(30.0).length(1800.0).speeds(vec!["15 ips".into(), "30 ips".into()]).levels(vec![-3.0, -4.0]).on_speed(move |i: &u32| said.set(format!("speed {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(tape_machine_view().position(30.0).length(1800.0).speeds(vec!["15 ips".into(), "30 ips".into()]).levels(vec![-3.0, -4.0]).on_speed(move |i: &u32| said.set(format!("speed {i}").into())))))
}

#[test]
fn tape_machine_view_overrides_copy() {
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
