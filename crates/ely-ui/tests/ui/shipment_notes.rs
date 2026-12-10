//! 0720 ShipmentNotes: generated from compose; renders and answers its checks.

use ely_logistics::{shipment_notes};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_notes().notes(vec!["CALL ON ARRIVAL".into()]).authors(vec!["A. BERG · 09:10".into()]).flags(vec!["FRAGILE".into()])))
}

#[test]
fn shipment_notes_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CALL ON ARRIVAL").unwrap(), "missing {}; on screen: {:?}", "text:CALL ON ARRIVAL", app.screen().texts());
}
