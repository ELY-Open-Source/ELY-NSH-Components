//! 2239 CapacityPlanner: generated from compose; renders and answers its checks.

use ely_industry::{capacity_planner};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(capacity_planner().weeks(vec!["W14".into(), "W15".into()]).lines(vec!["Line 1".into()]).loads(vec![vec![90.0, 130.0]]).capacity(120.0))))
}

#[test]
fn capacity_planner_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/120/").unwrap(), "missing {}; on screen: {:?}", "text:/120/", app.screen().texts());
}
