//! 2355 BalancingStatus: generated from compose; renders and answers its checks.

use ely_nsh_energy::{balancing_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(balancing_status().spread("38").running(true).checked(true).on_auto(move |b: &bool| said.set(format!("auto {b}").into())))))
}

#[test]
fn balancing_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Balancing active Balancing/i").unwrap(), "missing {}; on screen: {:?}", "label:/Balancing active Balancing/i", app.screen().texts());
    app.press("label:Auto balancing").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:auto false").unwrap(), "missing {}; on screen: {:?}", "text:said:auto false", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("BL_ACTIVE".into(), "QV0S0".into()), ("BL_AUTO".into(), "QV1S0".into()), ("BL_IDLE".into(), "QV2S0".into()), ("BL_MODULES".into(), "QV3S0".into()), ("BL_MV".into(), "QV4S0".into()), ("BL_OFF".into(), "QV5S0".into()), ("BL_ON".into(), "QV6S0".into()), ("BL_RUNNING".into(), "QV7S0".into()), ("BL_SERIES".into(), "QV8S0".into()), ("BL_SPREAD".into(), "QV9S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_energy::copy::register();
    ely_nsh_base::copy::set("energy", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(balancing_status().spread("38").running(true).checked(true).on_auto(move |b: &bool| said.set(format!("auto {b}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_energy::copy::register(); ely_nsh_base::copy::set("energy", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(balancing_status().spread("38").running(true).checked(true).on_auto(move |b: &bool| said.set(format!("auto {b}").into())))))
}

#[test]
fn balancing_status_overrides_copy() {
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
