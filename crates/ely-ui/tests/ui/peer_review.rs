//! 0965 PeerReview: generated from compose; renders and answers its checks.

use ely_education::{PeerReviewEvent, peer_review};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(peer_review().title("Lab report 3").criteria(vec!["Clarity".into()]).on_submit(move |e: &PeerReviewEvent| { if let PeerReviewEvent::Submit(s, _) = e { said.set(format!("scores {s:?}").into()) } })))
}

#[test]
fn peer_review_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:4 of 5").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:SUBMIT REVIEW").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scores [4]").unwrap(), "missing {}; on screen: {:?}", "text:said:scores [4]", app.screen().texts());
}
