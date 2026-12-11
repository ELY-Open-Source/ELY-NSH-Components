//! 2518 HousingApplication: generated from compose; renders and answers its checks.

use ely_gov::{housing_application};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(housing_application().kinds(vec!["Public rental".into()]))))
}

#[test]
fn housing_application_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:HOUSEHOLD SIZE").unwrap(), "missing {}; on screen: {:?}", "text:HOUSEHOLD SIZE", app.screen().texts());
    app.press("text:SUBMIT APPLICATION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Enter annual income").unwrap(), "missing {}; on screen: {:?}", "text:Enter annual income", app.screen().texts());
}
