//! 0697 ReviewModeration: generated from compose; renders and answers its checks.

use ely_commerce::{ReviewModerationEvent, review_moderation};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(review_moderation().authors(vec!["ANA".into()]).texts(vec!["GOOD".into()]).stars(vec![5]).on_decide(move |e: &ReviewModerationEvent| { let ReviewModerationEvent::Decide(i, p) = e; said.set(format!("decide {i} {p}").into()) })))
}

#[test]
fn review_moderation_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PUBLISH").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decide 0 true").unwrap(), "missing {}; on screen: {:?}", "text:said:decide 0 true", app.screen().texts());
    assert!(app.screen().matches("text:QUEUE CLEAR").unwrap(), "missing {}; on screen: {:?}", "text:QUEUE CLEAR", app.screen().texts());
}
