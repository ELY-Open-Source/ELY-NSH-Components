//! 1062 PlanPickerOnboarding: generated from compose; renders and answers its checks.

use ely_saas::{plan_picker_onboarding};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(plan_picker_onboarding().plans(vec!["Free".into(), "Pro".into()]).features(vec!["Seats".into()]).values(vec![vec!["1".into(), "10".into()]]).on_free(move || said.set("free".into())))))
}

#[test]
fn plan_picker_onboarding_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:START ON FREE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:free").unwrap(), "missing {}; on screen: {:?}", "text:said:free", app.screen().texts());
}
