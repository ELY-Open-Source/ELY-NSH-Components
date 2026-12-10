//! 0612 PriceRangeFilter: generated from compose; renders and answers its checks.

use ely_commerce::{price_range_filter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_range_filter().min(0.0).max(500.0).value(vec![40.0, 300.0]).spread(vec![4.0, 9.0, 3.0]).currency("USD")))
}

#[test]
fn price_range_filter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PRICE BOUNDS").unwrap(), "missing {}; on screen: {:?}", "text:PRICE BOUNDS", app.screen().texts());
}
