//! 0703 ShipmentCreateForm: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{ShipmentCreateFormEvent, shipment_create_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_create_form().services(vec!["GROUND".into(), "AIR".into()]).on_create(move |e: &ShipmentCreateFormEvent| { let ShipmentCreateFormEvent::Create(_, _, s, w) = e; said.set(format!("create {s} {w}").into()) })))
}

#[test]
fn shipment_create_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AIR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:BOOK SHIPMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:create 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:create 1 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SC_COLLAPSE".into(), "QV0S0 {name}".into()), ("SC_CREATE".into(), "QV1S0".into()), ("SC_EXPAND".into(), "QV2S0 {name}".into()), ("SC_FIELDS".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3 | QV3S4".into()), ("SC_FROM".into(), "QV4S0".into()), ("SC_ONE".into(), "QV5S0".into()), ("SC_PARCEL".into(), "QV6S0".into()), ("SC_RECIPIENT".into(), "QV7S0".into()), ("SC_SENDER".into(), "QV8S0".into()), ("SC_SERVICE".into(), "QV9S0".into()), ("SC_THREE".into(), "QV10S0".into()), ("SC_TITLE".into(), "QV11S0".into()), ("SC_TO".into(), "QV12S0".into()), ("SC_TWO".into(), "QV13S0".into()), ("SC_UNITS".into(), "QV14S0 | QV14S1".into()), ("SC_WEIGHT".into(), "QV15S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_create_form().services(vec!["GROUND".into(), "AIR".into()]).on_create(move |e: &ShipmentCreateFormEvent| { let ShipmentCreateFormEvent::Create(_, _, s, w) = e; said.set(format!("create {s} {w}").into()) })))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_create_form().services(vec!["GROUND".into(), "AIR".into()]).on_create(move |e: &ShipmentCreateFormEvent| { let ShipmentCreateFormEvent::Create(_, _, s, w) = e; said.set(format!("create {s} {w}").into()) })))
}

#[test]
fn shipment_create_form_overrides_copy() {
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
