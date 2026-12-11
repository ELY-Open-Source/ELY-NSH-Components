//! 2527 ChatTranscript: generated from compose; renders and answers its checks.

use ely_ai::{chat_transcript};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(chat_transcript().title("Trip plan").authors(vec!["You".into(), "Agent".into()]).messages(vec!["Find trains".into(), "Three options found".into()]).times(vec!["09:01".into(), "09:02".into()]).me("You").typing(vec!["Agent".into()]))))
}

#[test]
fn chat_transcript_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Three options found").unwrap(), "missing {}; on screen: {:?}", "text:Three options found", app.screen().texts());
    assert!(app.screen().matches("text:/Trip plan/i").unwrap(), "missing {}; on screen: {:?}", "text:/Trip plan/i", app.screen().texts());
}
