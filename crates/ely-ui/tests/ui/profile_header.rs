//! 1881 ProfileHeader: generated from compose; renders and answers its checks.

use ely_social::{profile_header};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(profile_header().name("Mara Quinn").handle("@mara").on_message(move || said.set("message".into())))))
}

#[test]
fn profile_header_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Send message").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:message").unwrap(), "missing {}; on screen: {:?}", "text:said:message", app.screen().texts());
}
