//! 1491 OutputSettings: generated from compose; renders and answers its checks.

use ely_nsh_video::{output_settings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_settings().encoders(vec!["x264".into(), "NVENC".into()]).bitrate(6000.0).expanded(true).on_keyframes(move |i: &u32| said.set(format!("keyframes {i}").into())))))
}

#[test]
fn output_settings_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:4 S").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:keyframes 2").unwrap(), "missing {}; on screen: {:?}", "text:said:keyframes 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OS_BITRATE".into(), "QV0S0".into()), ("OS_CHECKED".into(), "QV1S0 {item}".into()), ("OS_COLLAPSE".into(), "QV2S0 {name}".into()), ("OS_DESCRIPTION".into(), "QV3S0".into()), ("OS_ENCODER".into(), "QV4S0".into()), ("OS_EXPAND".into(), "QV5S0 {name}".into()), ("OS_INTERVALS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("OS_KEYFRAMES".into(), "QV7S0".into()), ("OS_PICK".into(), "QV8S0".into()), ("OS_TITLE".into(), "QV9S0".into()), ("OS_UNITS".into(), "QV10S0 | QV10S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_video::copy::register();
    ely_nsh_base::copy::set("video", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_settings().encoders(vec!["x264".into(), "NVENC".into()]).bitrate(6000.0).expanded(true).on_keyframes(move |i: &u32| said.set(format!("keyframes {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_video::copy::register(); ely_nsh_base::copy::set("video", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(output_settings().encoders(vec!["x264".into(), "NVENC".into()]).bitrate(6000.0).expanded(true).on_keyframes(move |i: &u32| said.set(format!("keyframes {i}").into())))))
}

#[test]
fn output_settings_overrides_copy() {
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
