//! 0423 PriceTargetRange: generated from compose; renders and answers its checks.

use ely_finance::{price_target_range};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(price_target_range().targets(vec![150.0, 220.0, 260.0]).price(200.0)))
}

#[test]
fn price_target_range_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Implied upside +10.0 %").unwrap(), "missing {}; on screen: {:?}", "label:Implied upside +10.0 %", app.screen().texts());
}
