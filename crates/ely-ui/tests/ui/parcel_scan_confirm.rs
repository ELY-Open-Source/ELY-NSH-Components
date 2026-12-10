//! 0782 ParcelScanConfirm: generated from compose; renders and answers its checks.

use ely_logistics::{parcel_scan_confirm};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(parcel_scan_confirm().prefix("1Z").expected(vec!["1Z999".into()])))
}

#[test]
fn parcel_scan_confirm_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NO MATCH").unwrap(), "missing {}; on screen: {:?}", "text:NO MATCH", app.screen().texts());
}
