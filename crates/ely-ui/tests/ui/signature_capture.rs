//! 0783 SignatureCapture: generated from compose; renders and answers its checks.

use ely_logistics::{signature_capture};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(signature_capture().recipient("A. BERG")))
}

#[test]
fn signature_capture_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Sign inside the frame to confirm delivery.").unwrap(), "missing {}; on screen: {:?}", "text:Sign inside the frame to confirm delivery.", app.screen().texts());
}
