//! 0878 TrendLabChart: generated from compose; renders and answers its checks.

use ely_medical::{trend_lab_chart};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(trend_lab_chart().tests(vec!["HbA1c".into()]).dates(vec!["JAN".into(), "APR".into()]).values(vec![vec![7.2, 6.8]]).unit("%")))
}

#[test]
fn trend_lab_chart_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:3 MONTHS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:ALL").unwrap(), "missing {}; on screen: {:?}", "text:ALL", app.screen().texts());
}
