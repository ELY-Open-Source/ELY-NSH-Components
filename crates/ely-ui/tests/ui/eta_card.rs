//! 0708 EtaCard: generated from compose; renders and answers its checks.

use ely_logistics::{eta_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(eta_card().window("14:00-16:00").confidence(0.8).stage(1)))
}

#[test]
fn eta_card_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:14:00-16:00").unwrap(), "missing {}; on screen: {:?}", "text:14:00-16:00", app.screen().texts());
}
