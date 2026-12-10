//! 0506 QrScanPay: generated from compose; renders and answers its checks.

use ely_banking::{qr_scan_pay};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(qr_scan_pay().merchant("CAFE NORD").src("stream://camera"))))
}

#[test]
fn qr_scan_pay_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Point camera at a payment QR code to scan.").unwrap(), "missing {}; on screen: {:?}", "text:Point camera at a payment QR code to scan.", app.screen().texts());
    app.press("label:Capture").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:CAFE NORD").unwrap(), "missing {}; on screen: {:?}", "text:CAFE NORD", app.screen().texts());
}
