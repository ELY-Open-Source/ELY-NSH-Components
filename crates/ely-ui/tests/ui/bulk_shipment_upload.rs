//! 0721 BulkShipmentUpload: generated from compose; renders and answers its checks.

use ely_logistics::{bulk_shipment_upload};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(bulk_shipment_upload().rows(vec![vec!["REF-1".into(), "A. BERG".into(), "OSLO".into(), "4".into()]]).errors(vec!["ROW 7: POSTCODE MISSING".into()])))
}

#[test]
fn bulk_shipment_upload_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:REF-1").unwrap(), "missing {}; on screen: {:?}", "text:REF-1", app.screen().texts());
    assert!(app.screen().matches("text:ROW 7: POSTCODE MISSING").unwrap(), "missing {}; on screen: {:?}", "text:ROW 7: POSTCODE MISSING", app.screen().texts());
}
