//! 1598 QrPairing: generated from compose; renders and answers its checks.

use ely_home::{qr_pairing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(qr_pairing())))
}

#[test]
fn qr_pairing_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Printed on the back of the device or manual.").unwrap(), "missing {}; on screen: {:?}", "text:Printed on the back of the device or manual.", app.screen().texts());
}
