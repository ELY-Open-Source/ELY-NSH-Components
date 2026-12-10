//! 0631 FreeShippingProgress: generated from compose; renders and answers its checks.

use ely_commerce::{free_shipping_progress};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(free_shipping_progress().subtotal(80.0).threshold(80.0).currency("USD")))
}

#[test]
fn free_shipping_progress_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Your order qualifies for free standard shipping.").unwrap(), "missing {}; on screen: {:?}", "text:Your order qualifies for free standard shipping.", app.screen().texts());
}
