//! 0731 ScanToVerify: generated from compose; renders and answers its checks.

use ely_logistics::{scan_to_verify};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scan_to_verify().expected(vec!["4006381".into()]).scanned(vec!["9999999".into()])))
}

#[test]
fn scan_to_verify_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:UNEXPECTED BARCODE").unwrap(), "missing {}; on screen: {:?}", "text:UNEXPECTED BARCODE", app.screen().texts());
}
