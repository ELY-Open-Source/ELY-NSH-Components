//! 0654 RefundSummary: generated from compose; renders and answers its checks.

use ely_commerce::{refund_summary};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(refund_summary().amounts(vec![49.0, 6.0, 5.0]).stage(1).method("VISA 4821").currency("USD")))
}

#[test]
fn refund_summary_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Total refund 50.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Total refund 50.00 USD", app.screen().texts());
}
