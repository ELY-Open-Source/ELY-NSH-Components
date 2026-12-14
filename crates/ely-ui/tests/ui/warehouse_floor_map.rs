//! 0722 WarehouseFloorMap: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{warehouse_floor_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(warehouse_floor_map().aisles(vec!["AISLE A".into(), "AISLE B".into()]).bays(vec!["01".into(), "02".into()]).fill(vec![vec![0.2, 0.9], vec![0.5, 0.1]])))
}

#[test]
fn warehouse_floor_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:AISLE B").unwrap(), "missing {}; on screen: {:?}", "text:AISLE B", app.screen().texts());
    assert!(app.screen().matches("text:Select a bay cell to inspect fill rate and pallet contents.").unwrap(), "missing {}; on screen: {:?}", "text:Select a bay cell to inspect fill rate and pallet contents.", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WF_CELL".into(), "QV0S0 {aisle} {bay}".into()), ("WF_HINT".into(), "QV1S0".into()), ("WF_LEGEND".into(), "QV2S0 | QV2S1".into()), ("WF_MAP".into(), "QV3S0".into()), ("WF_PERCENT".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(warehouse_floor_map().aisles(vec!["AISLE A".into(), "AISLE B".into()]).bays(vec!["01".into(), "02".into()]).fill(vec![vec![0.2, 0.9], vec![0.5, 0.1]])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(warehouse_floor_map().aisles(vec!["AISLE A".into(), "AISLE B".into()]).bays(vec!["01".into(), "02".into()]).fill(vec![vec![0.2, 0.9], vec![0.5, 0.1]])))
}

#[test]
fn warehouse_floor_map_overrides_copy() {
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
