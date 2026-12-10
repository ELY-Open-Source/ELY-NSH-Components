//! 0752 SafetyStockConfig: generated from compose; renders and answers its checks.

use ely_logistics::{safety_stock_config};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(safety_stock_config().level(95.0).lead(9.0).daily(10.0).spread(4.0)))
}

#[test]
fn safety_stock_config_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Safety stock 20 units").unwrap(), "missing {}; on screen: {:?}", "label:Safety stock 20 units", app.screen().texts());
    assert!(app.screen().matches("label:Reorder point 110 units").unwrap(), "missing {}; on screen: {:?}", "label:Reorder point 110 units", app.screen().texts());
}
