//! 2319 InverterStatus: generated from compose; renders and answers its checks.

use ely_nsh_energy::{inverter_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inverter_status().name("INV-07").state(3).running(true).on_run(move |b: &bool| said.set(format!("run {b}").into())))))
}

#[test]
fn inverter_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Fault$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Fault$/i", app.screen().texts());
    app.press("label:Inverter run switch").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run false").unwrap(), "missing {}; on screen: {:?}", "text:said:run false", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("IN_KW".into(), "QV0S0".into()), ("IN_META".into(), "QV1S0".into()), ("IN_OFF".into(), "QV2S0".into()), ("IN_ON".into(), "QV3S0".into()), ("IN_OUTPUT".into(), "QV4S0".into()), ("IN_READINGS".into(), "QV5S0".into()), ("IN_RUN".into(), "QV6S0".into()), ("IN_STATES".into(), "QV7S0 | QV7S1 | QV7S2 | QV7S3".into()), ("IN_TERMS".into(), "QV8S0 | QV8S1 | QV8S2 | QV8S3".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inverter_status().name("INV-07").state(3).running(true).on_run(move |b: &bool| said.set(format!("run {b}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(inverter_status().name("INV-07").state(3).running(true).on_run(move |b: &bool| said.set(format!("run {b}").into())))))
}

#[test]
fn inverter_status_overrides_copy() {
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
