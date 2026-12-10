//! 1532 GuestAccess: generated from compose; renders and answers its checks.

use ely_home::{guest_access};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(guest_access().code("482913").until("2026-12-20").on_revoke(move || said.set("revoke".into())))))
}

#[test]
fn guest_access_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:REVOKE CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:revoke").unwrap(), "missing {}; on screen: {:?}", "text:said:revoke", app.screen().texts());
}
