//! 0737 ReturnsInspection: generated from compose; renders and answers its checks.

use ely_logistics::{ReturnsInspectionEvent, returns_inspection};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(returns_inspection().item("LAMP-OAK").on_record(move |e: &ReturnsInspectionEvent| { let ReturnsInspectionEvent::Record(c, f, _) = e; said.set(format!("record {c} {f}").into()) })))
}

#[test]
fn returns_inspection_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCRAP").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:LOG INSPECTION").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:record 0 2").unwrap(), "missing {}; on screen: {:?}", "text:said:record 0 2", app.screen().texts());
}
