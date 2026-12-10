//! 0689 InventoryTable: generated from compose; renders and answers its checks.

use ely_commerce::{inventory_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(inventory_table().rows(vec![vec!["LAMP".into(), "LP-1".into(), "3".into(), "5".into()], vec!["DESK".into(), "DK-1".into(), "40".into(), "5".into()]])))
}

#[test]
fn inventory_table_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:DK-1").unwrap(), "missing {}; on screen: {:?}", "text:DK-1", app.screen().texts());
    app.press("label:Low stock only").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:DK-1").unwrap(), "still shows {}; on screen: {:?}", "text:DK-1", app.screen().texts());
}
