//! 2428 FeedbackRating: generated from compose; renders and answers its checks.

use ely_gov::{feedback_rating};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(feedback_rating().service("Passport renewal"))))
}

#[test]
fn feedback_rating_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Passport renewal$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Passport renewal$/i", app.screen().texts());
    assert!(app.screen().matches("text:OVERALL RATING").unwrap(), "missing {}; on screen: {:?}", "text:OVERALL RATING", app.screen().texts());
    app.press("text:FAST").unwrap();
    assert!(app.settle(), "the app never settled");
}
