//! 0657 WriteReviewForm: generated from compose; renders and answers its checks.

use ely_commerce::{write_review_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(write_review_form().product("LAMP").max(500)))
}

#[test]
fn write_review_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:POST REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:Select a star rating before posting.").unwrap(), "missing {}; on screen: {:?}", "text:Select a star rating before posting.", app.screen().texts());
}
