//! 2538 FeedbackThumbs: generated from compose; renders and answers its checks.

use ely_ai::{feedback_thumbs};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(feedback_thumbs().on_rate(move |v: &u32| said.set(format!("rate {v}").into())))))
}

#[test]
fn feedback_thumbs_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:NOT HELPFUL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:rate 2").unwrap(), "missing {}; on screen: {:?}", "text:said:rate 2", app.screen().texts());
    assert!(app.screen().matches("text:WHAT WENT WRONG?").unwrap(), "missing {}; on screen: {:?}", "text:WHAT WENT WRONG?", app.screen().texts());
}
