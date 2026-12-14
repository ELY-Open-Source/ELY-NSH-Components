//! 2383 HeatPumpControl: generated from compose; renders and answers its checks.

use ely_nsh_energy::{heat_pump_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(heat_pump_control().setpoint(21.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn heat_pump_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Off").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 3").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 3", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HP_ITEMS".into(), "QV0S0 | QV0S1 | QV0S2".into()), ("HP_MODE".into(), "QV1S0".into()), ("HP_MODES".into(), "QV2S0 | QV2S1 | QV2S2 | QV2S3".into()), ("HP_READINGS".into(), "QV3S0".into()), ("HP_SETPOINT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(heat_pump_control().setpoint(21.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(heat_pump_control().setpoint(21.0).on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn heat_pump_control_overrides_copy() {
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
