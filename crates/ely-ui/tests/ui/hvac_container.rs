//! 2346 HvacContainer: generated from compose; renders and answers its checks.

use ely_nsh_energy::{hvac_container};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hvac_container().running(false).readings(vec!["24.6 °C".into()]).on_run(move |b: &bool| said.set(format!("run {b}").into())))))
}

#[test]
fn hvac_container_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:24.6 °C").unwrap(), "missing {}; on screen: {:?}", "text:24.6 °C", app.screen().texts());
    app.press("label:Container HVAC").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run true").unwrap(), "missing {}; on screen: {:?}", "text:said:run true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("HC_DEGREES".into(), "QV0S0".into()), ("HC_ITEMS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("HC_OFF".into(), "QV2S0".into()), ("HC_ON".into(), "QV3S0".into()), ("HC_READINGS".into(), "QV4S0".into()), ("HC_RUN".into(), "QV5S0".into()), ("HC_SETPOINT".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hvac_container().running(false).readings(vec!["24.6 °C".into()]).on_run(move |b: &bool| said.set(format!("run {b}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hvac_container().running(false).readings(vec!["24.6 °C".into()]).on_run(move |b: &bool| said.set(format!("run {b}").into())))))
}

#[test]
fn hvac_container_overrides_copy() {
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
