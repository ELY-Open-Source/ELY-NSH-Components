//! 0722 WarehouseFloorMap: generated from compose; renders and answers its checks.

use ely_logistics::{warehouse_floor_map};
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
