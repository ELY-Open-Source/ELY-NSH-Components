//! 1835 VisaRequirement: generated from compose; renders and answers its checks.

use ely_travel::{visa_requirement};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(visa_requirement().result(2).on_source(move || said.set("source".into())))))
}

#[test]
fn visa_requirement_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:VISA NEEDED").unwrap(), "missing {}; on screen: {:?}", "text:VISA NEEDED", app.screen().texts());
    app.press("text:OFFICIAL ENTRY GUIDANCE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:source").unwrap(), "missing {}; on screen: {:?}", "text:said:source", app.screen().texts());
}
