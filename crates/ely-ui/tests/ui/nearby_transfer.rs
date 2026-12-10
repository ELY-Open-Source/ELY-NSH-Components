//! 0507 NearbyTransfer: generated from compose; renders and answers its checks.

use ely_banking::{nearby_transfer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(nearby_transfer().name("ANA").strength(4).amount(20.0).currency("USD")))
}

#[test]
fn nearby_transfer_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Paired Connected").unwrap(), "missing {}; on screen: {:?}", "label:Paired Connected", app.screen().texts());
    assert!(app.screen().matches("label:Amount to send 20.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Amount to send 20.00 USD", app.screen().texts());
}
