//! 1879 ContentWarning: generated from compose; renders and answers its checks.

use ely_social::{content_warning};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(content_warning().reason("Spoilers").text("The butler did it").on_reveal(move |v: &bool| said.set(format!("shown {v}").into())))))
}

#[test]
fn content_warning_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Show post/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shown true").unwrap(), "missing {}; on screen: {:?}", "text:said:shown true", app.screen().texts());
}
