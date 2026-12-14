//! 0707 LiveShipmentMap: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{live_shipment_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_shipment_map().route(vec![vec![0.0, 0.0], vec![4.0, 3.0]]).at(1).speed(72.0).eta("14:20")))
}

#[test]
fn live_shipment_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:14:20").unwrap(), "missing {}; on screen: {:?}", "text:14:20", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LM_ETA".into(), "QV0S0".into()), ("LM_KMH".into(), "QV1S0".into()), ("LM_MAP".into(), "QV2S0".into()), ("LM_SERIES".into(), "QV3S0 | QV3S1".into()), ("LM_SPEED".into(), "QV4S0".into()), ("LM_UNITS".into(), "QV5S0 | QV5S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_shipment_map().route(vec![vec![0.0, 0.0], vec![4.0, 3.0]]).at(1).speed(72.0).eta("14:20")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(live_shipment_map().route(vec![vec![0.0, 0.0], vec![4.0, 3.0]]).at(1).speed(72.0).eta("14:20")))
}

#[test]
fn live_shipment_map_overrides_copy() {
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
