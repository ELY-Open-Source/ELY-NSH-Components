//! 1103 PlanComparison: generated from compose; renders and answers its checks.

use ely_saas::{plan_comparison};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(plan_comparison().plans(vec!["Free".into(), "Pro".into()]).areas(vec!["Security".into()]).features(vec!["SSO".into()]).members(vec![0]).values(vec![vec!["–".into(), "Yes".into()]]).on_select(move |i: &u32| said.set(format!("feature {i}").into())))))
}

#[test]
fn plan_comparison_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SECURITY").unwrap(), "missing {}; on screen: {:?}", "text:SECURITY", app.screen().texts());
    app.press("text:SSO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:feature 0").unwrap(), "missing {}; on screen: {:?}", "text:said:feature 0", app.screen().texts());
}
