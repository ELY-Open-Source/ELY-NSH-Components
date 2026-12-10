//! 1732 FareEstimate: generated from compose; renders and answers its checks.

use ely_travel::{fare_estimate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fare_estimate().low(12.0).high(18.0).parts(vec!["Base fare".into()]).amounts(vec!["£4.00".into()]))))
}

#[test]
fn fare_estimate_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/base fare/i").unwrap(), "missing {}; on screen: {:?}", "text:/base fare/i", app.screen().texts());
}
