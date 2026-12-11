//! 2378 RatePlanCompare: generated from compose; renders and answers its checks.

use ely_energy::{rate_plan_compare};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(rate_plan_compare().plans(vec!["Flat".into(), "Time of use".into()]).values(vec![vec!["$0.21".into(), "$0.34".into()]]).best(1))))
}

#[test]
fn rate_plan_compare_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$0.34").unwrap(), "missing {}; on screen: {:?}", "text:$0.34", app.screen().texts());
}
