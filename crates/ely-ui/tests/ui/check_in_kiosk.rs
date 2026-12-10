//! 0843 CheckInKiosk: generated from compose; renders and answers its checks.

use ely_medical::{check_in_kiosk};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(check_in_kiosk().src("asset:/gallery/assets/take2.png")))
}

#[test]
fn check_in_kiosk_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SCAN CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("label:Booking code scanner").unwrap(), "missing {}; on screen: {:?}", "label:Booking code scanner", app.screen().texts());
}
