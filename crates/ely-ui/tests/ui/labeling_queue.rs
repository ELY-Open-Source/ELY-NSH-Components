//! 2598 LabelingQueue: generated from compose; renders and answers its checks.

use ely_ai::{labeling_queue};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(labeling_queue().item("Is this a refund request?").labels(vec!["Yes".into(), "No".into()]).done(4).total(10).on_skip(move || said.set("skip".into())))))
}

#[test]
fn labeling_queue_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Is this a refund request.$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Is this a refund request.$/i", app.screen().texts());
    app.press("text:SKIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:skip").unwrap(), "missing {}; on screen: {:?}", "text:said:skip", app.screen().texts());
}
