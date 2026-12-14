//! 2189 PumpControl: generated from compose; renders and answers its checks.

use ely_nsh_industry::{pump_control};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pump_control().name("P-101A").speed(70.0).hours(1280.0).on_run(move |v: &bool| said.set(format!("run {v}").into())))))
}

#[test]
fn pump_control_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1280").unwrap(), "missing {}; on screen: {:?}", "text:1280", app.screen().texts());
    app.press("label:Pump power").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run true").unwrap(), "missing {}; on screen: {:?}", "text:said:run true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PU_HOURS".into(), "QV0S0".into()), ("PU_HOUR_UNIT".into(), "QV1S0".into()), ("PU_OFF".into(), "QV2S0".into()), ("PU_ON".into(), "QV3S0".into()), ("PU_POWER".into(), "QV4S0".into()), ("PU_RUNNING".into(), "QV5S0".into()), ("PU_SPEED".into(), "QV6S0".into()), ("PU_STATE".into(), "QV7S0".into()), ("PU_STOPPED".into(), "QV8S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_industry::copy::register();
    ely_nsh_base::copy::set("industry", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pump_control().name("P-101A").speed(70.0).hours(1280.0).on_run(move |v: &bool| said.set(format!("run {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_industry::copy::register(); ely_nsh_base::copy::set("industry", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pump_control().name("P-101A").speed(70.0).hours(1280.0).on_run(move |v: &bool| said.set(format!("run {v}").into())))))
}

#[test]
fn pump_control_overrides_copy() {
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
