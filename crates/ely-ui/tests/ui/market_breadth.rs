//! 0373 MarketBreadth: generated from compose; renders and answers its checks.

use ely_finance::{market_breadth};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(market_breadth().values(vec![1800.0, 1200.0, 100.0, 140.0, 35.0])))
}

#[test]
fn market_breadth_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1800").unwrap(), "missing {}; on screen: {:?}", "text:1800", app.screen().texts());
    assert!(app.screen().matches("label:Advance ratio").unwrap(), "missing {}; on screen: {:?}", "label:Advance ratio", app.screen().texts());
}
