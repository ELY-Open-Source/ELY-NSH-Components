//! 0691 OrderFulfillmentQueue: generated from compose; renders and answers its checks.

use ely_commerce::{order_fulfillment_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(order_fulfillment_queue().orders(vec!["NS-1 · 2 ITEMS".into()]).stages(vec![0])))
}

#[test]
fn order_fulfillment_queue_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NS-1 · 2 ITEMS").unwrap(), "missing {}; on screen: {:?}", "text:NS-1 · 2 ITEMS", app.screen().texts());
}
