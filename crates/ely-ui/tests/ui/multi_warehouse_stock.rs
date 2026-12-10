//! 0754 MultiWarehouseStock: generated from compose; renders and answers its checks.

use ely_logistics::{multi_warehouse_stock};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(multi_warehouse_stock().skus(vec!["LP-1".into()]).warehouses(vec!["OSLO".into(), "BERGEN".into()]).units(vec![vec![30.0, 10.0]])))
}

#[test]
fn multi_warehouse_stock_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:BERGEN").unwrap(), "missing {}; on screen: {:?}", "text:BERGEN", app.screen().texts());
    assert!(app.screen().matches("text:Select any cell to inspect site allocation and inbound POs.").unwrap(), "missing {}; on screen: {:?}", "text:Select any cell to inspect site allocation and inbound POs.", app.screen().texts());
}
