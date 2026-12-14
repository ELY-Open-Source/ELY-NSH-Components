//! 2508 WaterSupplyStatus: generated from compose; renders and answers its checks.

use ely_nsh_gov::{water_supply_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_supply_status().reservoir(0.72).rows(vec![vec!["Old Town".into(), "Normal".into(), "0.32 MPa".into()]]).planned(vec!["Main repair, Elm Rd".into()]).dates(vec!["Dec 12 22:00-04:00".into()]))))
}

#[test]
fn water_supply_status_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^0.32 MPa$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^0.32 MPa$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^Main repair, Elm Rd$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Main repair, Elm Rd$/i", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WS_AREAS".into(), "QV0S0".into()), ("WS_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("WS_NONE".into(), "QV2S0".into()), ("WS_NO_WORKS".into(), "QV3S0".into()), ("WS_PLANNED".into(), "QV4S0".into()), ("WS_READOUT".into(), "QV5S0 {value}".into()), ("WS_RESERVOIR".into(), "QV6S0".into()), ("WS_SORT".into(), "QV7S0 {column}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_supply_status().reservoir(0.72).rows(vec![vec!["Old Town".into(), "Normal".into(), "0.32 MPa".into()]]).planned(vec!["Main repair, Elm Rd".into()]).dates(vec!["Dec 12 22:00-04:00".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(water_supply_status().reservoir(0.72).rows(vec![vec!["Old Town".into(), "Normal".into(), "0.32 MPa".into()]]).planned(vec!["Main repair, Elm Rd".into()]).dates(vec!["Dec 12 22:00-04:00".into()]))))
}

#[test]
fn water_supply_status_overrides_copy() {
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
