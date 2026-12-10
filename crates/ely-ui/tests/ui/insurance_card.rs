//! 0825 InsuranceCard: generated from compose; renders and answers its checks.

use ely_medical::{insurance_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(insurance_card().insurer("FJORD HEALTH").member("Ingrid Lie").id("FH-204718").group("G-88")))
}

#[test]
fn insurance_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Ingrid Lie").unwrap(), "missing {}; on screen: {:?}", "text:Ingrid Lie", app.screen().texts());
}
