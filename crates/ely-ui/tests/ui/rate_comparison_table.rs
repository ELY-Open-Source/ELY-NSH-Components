//! 0566 RateComparisonTable: generated from compose; renders and answers its checks.

use ely_banking::{rate_comparison_table};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(rate_comparison_table().lenders(vec!["NORD".into(), "VELD".into()]).aprs(vec![6.5, 5.9])))
}

#[test]
fn rate_comparison_table_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:5.90%").unwrap(), "missing {}; on screen: {:?}", "text:5.90%", app.screen().texts());
}
