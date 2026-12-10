//! 0714 ShipmentDocuments: generated from compose; renders and answers its checks.

use ely_logistics::{shipment_documents};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(shipment_documents().files(vec!["CMR-0412.pdf".into()]).sizes(vec![48000.0]).dates(vec!["APR 2".into()]).on_all(move || said.set("all".into()))))
}

#[test]
fn shipment_documents_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:CMR-0412.PDF").unwrap(), "missing {}; on screen: {:?}", "text:CMR-0412.PDF", app.screen().texts());
    app.press("text:DOWNLOAD ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all").unwrap(), "missing {}; on screen: {:?}", "text:said:all", app.screen().texts());
}
