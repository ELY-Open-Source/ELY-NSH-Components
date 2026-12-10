//! 1229 QueryPlanView: generated from compose; renders and answers its checks.

use ely_devtools::{query_plan_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(query_plan_view().steps(vec!["Sort".into(), "Seq Scan on users".into()]).depths(vec![0, 1]).rows(vec![100.0, 100.0]).costs(vec![12.0, 40.0]))))
}

#[test]
fn query_plan_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:FULL TABLE SCAN").unwrap(), "missing {}; on screen: {:?}", "text:FULL TABLE SCAN", app.screen().texts());
}
