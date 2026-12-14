//! 0882 WindowLevelControl: generated from compose; renders and answers its checks.

use ely_nsh_medical::{WindowLevelControlEvent, window_level_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(window_level_control().on_change(move |e: &WindowLevelControlEvent| { let WindowLevelControlEvent::Change(w, l) = e; said.set(format!("wl {w:.0} {l:.0}").into()) })))
}

#[test]
fn window_level_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LUNG").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:wl 1500 -600").unwrap(), "missing {}; on screen: {:?}", "text:said:wl 1500 -600", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WW_HU".into(), "QV0S0".into()), ("WW_KNOB".into(), "QV1S0 | QV1S1 | QV1S2 {outer} {inner}".into()), ("WW_PRESETS".into(), "QV2S0".into()), ("WW_PRESET_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("WW_READOUT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_medical::copy::register();
    ely_nsh_base::copy::set("medical", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(window_level_control().on_change(move |e: &WindowLevelControlEvent| { let WindowLevelControlEvent::Change(w, l) = e; said.set(format!("wl {w:.0} {l:.0}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_medical::copy::register(); ely_nsh_base::copy::set("medical", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(window_level_control().on_change(move |e: &WindowLevelControlEvent| { let WindowLevelControlEvent::Change(w, l) = e; said.set(format!("wl {w:.0} {l:.0}").into()) })))
}

#[test]
fn window_level_control_overrides_copy() {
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
