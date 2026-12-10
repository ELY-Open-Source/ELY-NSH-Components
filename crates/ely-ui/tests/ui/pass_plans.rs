//! 1783 PassPlans: generated from compose; renders and answers its checks.

use ely_travel::{pass_plans};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pass_plans().plans(vec!["Day Pass".into()]))))
}

#[test]
fn pass_plans_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/day pass/i").unwrap(), "missing {}; on screen: {:?}", "text:/day pass/i", app.screen().texts());
}
