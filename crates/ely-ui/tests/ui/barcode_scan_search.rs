//! 0625 BarcodeScanSearch: generated from compose; renders and answers its checks.

use ely_commerce::{barcode_scan_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(barcode_scan_search().found("4006381333931").on_search(move |c: &String| said.set(format!("code {c}").into()))))
}

#[test]
fn barcode_scan_search_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Align the product barcode inside the frame or enter the EAN manually.").unwrap(), "missing {}; on screen: {:?}", "text:Align the product barcode inside the frame or enter the EAN manually.", app.screen().texts());
}
