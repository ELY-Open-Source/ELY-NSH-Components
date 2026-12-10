//! 1047 MagicLinkForm: generated from compose; renders and answers its checks.

use ely_saas::{magic_link_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(magic_link_form().email("ana@nord.io").on_send(move |v: &String| said.set(format!("send {v}").into()))))
}

#[test]
fn magic_link_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SEND LINK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send ana@nord.io").unwrap(), "missing {}; on screen: {:?}", "text:said:send ana@nord.io", app.screen().texts());
    assert!(app.screen().matches("text:Check your inbox for the sign-in link.").unwrap(), "missing {}; on screen: {:?}", "text:Check your inbox for the sign-in link.", app.screen().texts());
}
