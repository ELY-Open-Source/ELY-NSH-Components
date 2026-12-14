//! 2462 SupplyInventory: generated from compose; renders and answers its checks.

use ely_nsh_gov::{supply_inventory};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(supply_inventory().warehouses(vec!["Depot 1".into(), "Depot 2".into()]).items(vec!["Water (L)".into()]).stock(vec![8000.0]).need(vec![12000.0]).on_warehouse(move |i: &u32| said.set(format!("warehouse {i}").into())))))
}

#[test]
fn supply_inventory_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^4000$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^4000$/i", app.screen().texts());
    app.press("text:/^Depot 2$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:warehouse 1").unwrap(), "missing {}; on screen: {:?}", "text:said:warehouse 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("SI_CHART".into(), "QV0S0".into()), ("SI_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2 | QV1S3".into()), ("SI_NONE".into(), "QV2S0".into()), ("SI_SERIES".into(), "QV3S0 | QV3S1".into()), ("SI_SORT".into(), "QV4S0 {column}".into()), ("SI_TABLE".into(), "QV5S0".into()), ("SI_WAREHOUSES".into(), "QV6S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(supply_inventory().warehouses(vec!["Depot 1".into(), "Depot 2".into()]).items(vec!["Water (L)".into()]).stock(vec![8000.0]).need(vec![12000.0]).on_warehouse(move |i: &u32| said.set(format!("warehouse {i}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(supply_inventory().warehouses(vec!["Depot 1".into(), "Depot 2".into()]).items(vec!["Water (L)".into()]).stock(vec![8000.0]).need(vec![12000.0]).on_warehouse(move |i: &u32| said.set(format!("warehouse {i}").into())))))
}

#[test]
fn supply_inventory_overrides_copy() {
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
