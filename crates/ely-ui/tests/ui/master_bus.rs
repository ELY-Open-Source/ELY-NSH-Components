//! 1298 MasterBus: generated from compose; renders and answers its checks.

use ely_nsh_audio::{master_bus};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(master_bus().levels(vec![-3.0, -2.0]).fader(0.0).peak(-1.2).on_limit(move |v: &bool| said.set(format!("limit {v}").into())))))
}

#[test]
fn master_bus_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-1.2").unwrap(), "missing {}; on screen: {:?}", "text:-1.2", app.screen().texts());
    app.press("label:Master limiter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:limit true").unwrap(), "missing {}; on screen: {:?}", "text:said:limit true", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("MB_FADER".into(), "QV0S0".into()), ("MB_LIMITER".into(), "QV1S0".into()), ("MB_METERS".into(), "QV2S0".into()), ("MB_OFF".into(), "QV3S0".into()), ("MB_ON".into(), "QV4S0".into()), ("MB_PEAK".into(), "QV5S0".into()), ("MB_PEAK_UNIT".into(), "QV6S0".into()), ("MB_READOUT".into(), "QV7S0 {value}".into()), ("MB_SIDES".into(), "QV8S0 | QV8S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_audio::copy::register();
    ely_nsh_base::copy::set("audio", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(master_bus().levels(vec![-3.0, -2.0]).fader(0.0).peak(-1.2).on_limit(move |v: &bool| said.set(format!("limit {v}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_audio::copy::register(); ely_nsh_base::copy::set("audio", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(master_bus().levels(vec![-3.0, -2.0]).fader(0.0).peak(-1.2).on_limit(move |v: &bool| said.set(format!("limit {v}").into())))))
}

#[test]
fn master_bus_overrides_copy() {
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
