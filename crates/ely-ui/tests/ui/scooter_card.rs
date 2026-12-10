//! 1768 ScooterCard: generated from compose; renders and answers its checks.

use ely_travel::{scooter_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scooter_card().id("SC-2041").on_ring(move || said.set("ring".into())))))
}

#[test]
fn scooter_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RING BELL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:ring").unwrap(), "missing {}; on screen: {:?}", "text:said:ring", app.screen().texts());
}
