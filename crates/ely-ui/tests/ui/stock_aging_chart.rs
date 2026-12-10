//! 0751 StockAgingChart: generated from compose; renders and answers its checks.

use ely_logistics::{stock_aging_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(stock_aging_chart().warehouses(vec!["OSLO DC".into()]).bands(vec![vec![100.0], vec![40.0], vec![20.0], vec![12.0]])))
}

#[test]
fn stock_aging_chart_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Over 90 days 12 units").unwrap(), "missing {}; on screen: {:?}", "label:Over 90 days 12 units", app.screen().texts());
}
