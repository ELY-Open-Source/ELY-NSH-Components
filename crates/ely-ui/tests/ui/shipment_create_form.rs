//! 0703 ShipmentCreateForm: generated from compose; renders and answers its checks.

use ely_logistics::{ShipmentCreateFormEvent, shipment_create_form};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_create_form().services(vec!["GROUND".into(), "AIR".into()]).on_create(move |e: &ShipmentCreateFormEvent| { let ShipmentCreateFormEvent::Create(_, _, s, w) = e; said.set(format!("create {s} {w}").into()) })))
}

#[test]
fn shipment_create_form_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:AIR").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:BOOK SHIPMENT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:create 1 1").unwrap(), "missing {}; on screen: {:?}", "text:said:create 1 1", app.screen().texts());
}
