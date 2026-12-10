//! 1846 TextMessage: generated from compose; renders and answers its checks.

use ely_social::{text_message};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(text_message().text("Running ten minutes late.").time("09:20").on_copy(move || said.set("copied".into())))))
}

#[test]
fn text_message_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Copy message").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:copied").unwrap(), "missing {}; on screen: {:?}", "text:said:copied", app.screen().texts());
}
