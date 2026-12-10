//! 0747 ReplenishmentSuggest: generated from compose; renders and answers its checks.

use ely_logistics::{replenishment_suggest};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(replenishment_suggest().skus(vec!["LP-1".into(), "RG-2".into()]).quantities(vec![2.0, 1.0]).costs(vec![50.0, 50.5]).currency("EUR").on_order(move |v: &Vec<f64>| said.set(format!("order {}", v.iter().sum::<f64>()).into()))))
}

#[test]
fn replenishment_suggest_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Estimated order cost 150.50 EUR").unwrap(), "missing {}; on screen: {:?}", "label:Estimated order cost 150.50 EUR", app.screen().texts());
    app.press("text:PLACE ORDERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:order 3").unwrap(), "missing {}; on screen: {:?}", "text:said:order 3", app.screen().texts());
}
