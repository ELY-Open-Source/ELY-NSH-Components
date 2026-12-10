//! 0680 TieredDiscountBar: generated from compose; renders and answers its checks.

use ely_commerce::{tiered_discount_bar};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(tiered_discount_bar().subtotal(120.0).thresholds(vec![50.0, 100.0]).rewards(vec!["$5 OFF".into(), "$15 OFF".into()]).currency("USD")))
}

#[test]
fn tiered_discount_bar_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Maximum savings tier unlocked.").unwrap(), "missing {}; on screen: {:?}", "text:Maximum savings tier unlocked.", app.screen().texts());
}
