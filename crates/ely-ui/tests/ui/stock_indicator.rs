//! 0595 StockIndicator: generated from compose; renders and answers its checks.

use ely_commerce::{stock_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_indicator().count(3).low(5).full(40)))
}

#[test]
fn stock_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LOW STOCK").unwrap(), "missing {}; on screen: {:?}", "text:LOW STOCK", app.screen().texts());
}
