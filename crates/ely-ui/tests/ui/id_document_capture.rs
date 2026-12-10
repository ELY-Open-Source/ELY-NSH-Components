//! 0571 IdDocumentCapture: generated from compose; renders and answers its checks.

use ely_banking::{id_document_capture};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(id_document_capture().src("stream://camera").on_capture(move |e: &ely_banking::IdDocumentCaptureEvent| { let ely_banking::IdDocumentCaptureEvent::Capture(k, s) = e; said.set(format!("shot {k} {s}").into()) }))))
}

#[test]
fn id_document_capture_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Capture").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shot 0 0").unwrap(), "missing {}; on screen: {:?}", "text:said:shot 0 0", app.screen().texts());
}
