//! 2529 StreamingMessage: generated from compose; renders and answers its checks.

use ely_ai::{streaming_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(streaming_message().author("Agent").text("Drafting the summary").running(true).tokens(42.0).on_stop(move || said.set("stop".into())))))
}

#[test]
fn streaming_message_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Drafting the summary").unwrap(), "missing {}; on screen: {:?}", "text:Drafting the summary", app.screen().texts());
    app.press("text:STOP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:stop").unwrap(), "missing {}; on screen: {:?}", "text:said:stop", app.screen().texts());
}
