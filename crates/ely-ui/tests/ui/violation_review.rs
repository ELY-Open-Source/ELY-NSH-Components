//! 2480 ViolationReview: generated from compose; renders and answers its checks.

use ely_gov::{ViolationReviewEvent, violation_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(violation_review().case("V-55012").facts(vec!["B·82K19".into(), "Red light".into()]).on_decide(move |e: &ViolationReviewEvent| { let ViolationReviewEvent::Decide(a, _) = e; said.set(format!("approved {a}").into()) }))))
}

#[test]
fn violation_review_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^B·82K19$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^B·82K19$/i", app.screen().texts());
    app.press("text:APPROVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:approved true").unwrap(), "missing {}; on screen: {:?}", "text:said:approved true", app.screen().texts());
}
