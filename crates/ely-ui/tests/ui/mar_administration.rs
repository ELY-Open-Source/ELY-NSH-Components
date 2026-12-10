//! 0902 MarAdministration: generated from compose; renders and answers its checks.

use ely_medical::{MarAdministrationEvent, mar_administration};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(mar_administration().rows(vec![vec!["08:00".into(), "Metoprolol".into(), "25 mg".into(), "PO".into()]]).on_record(move |e: &MarAdministrationEvent| { let MarAdministrationEvent::Record(i, k) = e; said.set(format!("record {i} {k}").into()) })))
}

#[test]
fn mar_administration_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:Metoprolol").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:HELD >> nth=1").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:record 0 1").unwrap(), "missing {}; on screen: {:?}", "text:said:record 0 1", app.screen().texts());
}
