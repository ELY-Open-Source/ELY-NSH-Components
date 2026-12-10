//! 1056 InviteAccept: generated from compose; renders and answers its checks.

use ely_saas::{invite_accept};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(invite_accept().workspace("Nord").inviter("Ana").role("Editor").members(vec!["Ana Berg".into()]).on_decline(move || said.set("decline".into()))))
}

#[test]
fn invite_accept_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:DECLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:decline").unwrap(), "missing {}; on screen: {:?}", "text:said:decline", app.screen().texts());
}
