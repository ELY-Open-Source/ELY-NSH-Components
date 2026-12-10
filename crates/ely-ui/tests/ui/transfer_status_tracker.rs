//! 0509 TransferStatusTracker: generated from compose; renders and answers its checks.

use ely_banking::{transfer_status_tracker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(transfer_status_tracker().value(3).reference("TX42")))
}

#[test]
fn transfer_status_tracker_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:TX42").unwrap(), "missing {}; on screen: {:?}", "text:TX42", app.screen().texts());
    assert!(app.screen().matches("label:In transit Complete").unwrap(), "missing {}; on screen: {:?}", "label:In transit Complete", app.screen().texts());
}
