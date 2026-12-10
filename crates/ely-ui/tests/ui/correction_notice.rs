//! 1973 CorrectionNotice: generated from compose; renders and answers its checks.

use ely_media::{correction_notice};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(correction_notice().wrong("Tuesday").right("Monday").time("10:00").on_earlier(move || said.set("earlier".into())))))
}

#[test]
fn correction_notice_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:EARLIER VERSION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:earlier").unwrap(), "missing {}; on screen: {:?}", "text:said:earlier", app.screen().texts());
}
