//! 2417 EligibilityChecker: generated from compose; renders and answers its checks.

use ely_gov::{eligibility_checker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(eligibility_checker().questions(vec!["Do you live in the city?".into()]).needed(vec![0]).on_result(move |b: &bool| said.set(format!("result {b}").into())))))
}

#[test]
fn eligibility_checker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Do you live in the city.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Do you live in the city.$/i", app.screen().texts());
    app.press("text:Yes").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:result true").unwrap(), "missing {}; on screen: {:?}", "text:said:result true", app.screen().texts());
}
