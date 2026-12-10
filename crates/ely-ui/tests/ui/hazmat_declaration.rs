//! 0719 HazmatDeclaration: generated from compose; renders and answers its checks.

use ely_logistics::{hazmat_declaration};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(hazmat_declaration().value("1266")))
}

#[test]
fn hazmat_declaration_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:No dangerous goods declared for this shipment.").unwrap(), "missing {}; on screen: {:?}", "text:No dangerous goods declared for this shipment.", app.screen().texts());
    app.press("label:Contains hazmat").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:No dangerous goods declared for this shipment.").unwrap(), "still shows {}; on screen: {:?}", "text:No dangerous goods declared for this shipment.", app.screen().texts());
}
