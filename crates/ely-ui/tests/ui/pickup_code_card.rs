//! 0662 PickupCodeCard: generated from compose; renders and answers its checks.

use ely_commerce::{pickup_code_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pickup_code_card().code("482913").store("PIER 4").hours("9-21")))
}

#[test]
fn pickup_code_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PIER 4").unwrap(), "missing {}; on screen: {:?}", "text:PIER 4", app.screen().texts());
}
