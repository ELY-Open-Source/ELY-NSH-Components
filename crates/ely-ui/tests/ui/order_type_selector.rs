//! 0382 OrderTypeSelector: generated from compose; renders and answers its checks.

use ely_finance::{OrderTypeSelectorVariant, order_type_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(view().child(order_type_selector().on_change(move |i: &u32| said.set(format!("type {i}").into()))).child(order_type_selector().variant(OrderTypeSelectorVariant::Deposit))))
}

#[test]
fn order_type_selector_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Order type").unwrap(), "missing {}; on screen: {:?}", "label:Order type", app.screen().texts());
    assert!(app.screen().matches("label:Deposit method").unwrap(), "missing {}; on screen: {:?}", "label:Deposit method", app.screen().texts());
}
