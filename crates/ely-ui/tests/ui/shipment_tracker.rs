//! 0649 ShipmentTracker: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{shipment_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_tracker().stage(2).carrier("POSTNORD").number("PN0042").eta("APR 14")))
}

#[test]
fn shipment_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PN0042").unwrap(), "missing {}; on screen: {:?}", "text:PN0042", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TR_COPY".into(), "QV0S0".into()), ("TR_DONE".into(), "QV1S0".into()), ("TR_ETA".into(), "QV2S0 {when}".into()), ("TR_MOVING".into(), "QV3S0".into()), ("TR_MOVING_OFF".into(), "QV4S0".into()), ("TR_MOVING_ON".into(), "QV5S0".into()), ("TR_NEXT".into(), "QV6S0".into()), ("TR_NOW".into(), "QV7S0".into()), ("TR_NUMBER".into(), "QV8S0".into()), ("TR_STAGES".into(), "QV9S0 | QV9S1 | QV9S2 | QV9S3 | QV9S4".into()), ("TR_STEP".into(), "QV10S0 {n} {total} {name} {state}".into()), ("TR_TITLE".into(), "QV11S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_tracker().stage(2).carrier("POSTNORD").number("PN0042").eta("APR 14")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_tracker().stage(2).carrier("POSTNORD").number("PN0042").eta("APR 14")))
}

#[test]
fn shipment_tracker_overrides_copy() {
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
