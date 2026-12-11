//! 2469 DamageAssessment: generated from compose; renders and answers its checks.

use ely_gov::{DamageAssessmentEvent, damage_assessment};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(damage_assessment().address("12 Mill Lane").on_record(move |e: &DamageAssessmentEvent| { let DamageAssessmentEvent::Record(g, _) = e; said.set(format!("grade {g}").into()) }))))
}

#[test]
fn damage_assessment_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^12 Mill Lane$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^12 Mill Lane$/i", app.screen().texts());
    app.press("text:MAJOR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SAVE ASSESSMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:grade 2").unwrap(), "missing {}; on screen: {:?}", "text:said:grade 2", app.screen().texts());
}
