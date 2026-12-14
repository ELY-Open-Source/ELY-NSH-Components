//! 0810 CarbonFootprintCard: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{carbon_footprint_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(carbon_footprint_card().total(412.6).modes(vec![300.0, 40.0, 60.0, 12.6]).per_shipment("8.4 KG").change("-2.0%")))
}

#[test]
fn carbon_footprint_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total CO2e 412.6 t").unwrap(), "missing {}; on screen: {:?}", "label:Total CO2e 412.6 t", app.screen().texts());
    assert!(app.screen().matches("text:8.4 KG").unwrap(), "missing {}; on screen: {:?}", "text:8.4 KG", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CE_DOWN".into(), "QV0S0 {delta}".into()), ("CE_METHOD".into(), "QV1S0".into()), ("CE_MODES".into(), "QV2S0".into()), ("CE_MODE_NAMES".into(), "QV3S0 | QV3S1 | QV3S2 | QV3S3".into()), ("CE_PER".into(), "QV4S0".into()), ("CE_PERIOD".into(), "QV5S0".into()), ("CE_SUM".into(), "QV6S0".into()), ("CE_TERMS".into(), "QV7S0 | QV7S1 | QV7S2".into()), ("CE_TITLE".into(), "QV8S0".into()), ("CE_TONNES".into(), "QV9S0".into()), ("CE_TOTAL".into(), "QV10S0".into()), ("CE_UP".into(), "QV11S0 {delta}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(carbon_footprint_card().total(412.6).modes(vec![300.0, 40.0, 60.0, 12.6]).per_shipment("8.4 KG").change("-2.0%")))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(carbon_footprint_card().total(412.6).modes(vec![300.0, 40.0, 60.0, 12.6]).per_shipment("8.4 KG").change("-2.0%")))
}

#[test]
fn carbon_footprint_card_overrides_copy() {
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
