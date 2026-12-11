//! 2377 BillPrediction: generated from compose; renders and answers its checks.

use ely_energy::{bill_prediction};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bill_prediction().predicted("$148").delta("+9%"))))
}

#[test]
fn bill_prediction_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$148").unwrap(), "missing {}; on screen: {:?}", "text:$148", app.screen().texts());
}
