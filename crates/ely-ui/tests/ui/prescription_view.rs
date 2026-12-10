//! 0898 PrescriptionView: generated from compose; renders and answers its checks.

use ely_medical::{prescription_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(prescription_view().rx("RX-2026-04812").details(vec!["Dr. Eva Lund".into()]).on_send(move || said.set("send".into()))))
}

#[test]
fn prescription_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Dr. Eva Lund").unwrap(), "missing {}; on screen: {:?}", "text:Dr. Eva Lund", app.screen().texts());
    app.press("text:SEND TO PHARMACY").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:send").unwrap(), "missing {}; on screen: {:?}", "text:said:send", app.screen().texts());
}
