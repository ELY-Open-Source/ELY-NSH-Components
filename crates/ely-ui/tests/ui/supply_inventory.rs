//! 2462 SupplyInventory: generated from compose; renders and answers its checks.

use ely_gov::{supply_inventory};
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
