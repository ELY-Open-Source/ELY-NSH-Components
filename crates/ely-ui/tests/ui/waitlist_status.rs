//! 1013 WaitlistStatus: generated from compose; renders and answers its checks.

use ely_education::{waitlist_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(waitlist_status().course("BIO 101-A").place(4).on_leave(move || said.set("leave".into()))))
}

#[test]
fn waitlist_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:LEAVE WAITLIST").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LEAVE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:leave").unwrap(), "missing {}; on screen: {:?}", "text:said:leave", app.screen().texts());
}
