//! 0784 PhotoProofCapture: generated from compose; renders and answers its checks.

use ely_logistics::{photo_proof_capture};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(photo_proof_capture().src("asset:/gallery/assets/take2.png").on_capture(move || said.set("capture".into()))))
}

#[test]
fn photo_proof_capture_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Capture").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:capture").unwrap(), "missing {}; on screen: {:?}", "text:said:capture", app.screen().texts());
}
