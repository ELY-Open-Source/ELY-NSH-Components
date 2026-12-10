//! 0749 InventoryAdjustment: generated from compose; renders and answers its checks.

use ely_logistics::{inventory_adjustment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_adjustment().sku("LP-1").stock(40.0)))
}

#[test]
fn inventory_adjustment_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:New balance 40 units").unwrap(), "missing {}; on screen: {:?}", "label:New balance 40 units", app.screen().texts());
}
