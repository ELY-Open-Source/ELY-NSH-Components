//! 1755 FareCalculator: generated from compose; renders and answers its checks.

use ely_travel::{fare_calculator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(fare_calculator().zones(vec!["1".into(), "2".into(), "3".into()]).to(2).base(2.0).per_zone(1.0).on_change(move |v: &f64| said.set(format!("fare {v}").into())))))
}

#[test]
fn fare_calculator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CHILD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:fare 2").unwrap(), "missing {}; on screen: {:?}", "text:said:fare 2", app.screen().texts());
}
