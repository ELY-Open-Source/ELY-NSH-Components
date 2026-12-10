//! 1631 WarningPopup: generated from compose; renders and answers its checks.

use ely_car::{warning_popup};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(warning_popup().open(true).title("Low oil pressure").body("Stop safely").on_acknowledge(move || said.set("ack".into()))))
}

#[test]
fn warning_popup_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ACKNOWLEDGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ack").unwrap(), "missing {}; on screen: {:?}", "text:said:ack", app.screen().texts());
}
