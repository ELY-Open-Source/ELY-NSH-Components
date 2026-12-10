//! 1735 DriverArrivingCard: generated from compose; renders and answers its checks.

use ely_travel::{driver_arriving_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(driver_arriving_card().driver("Sam").on_contact(move |i: &u32| said.set(format!("contact {i}").into())))))
}

#[test]
fn driver_arriving_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:contact 1").unwrap(), "missing {}; on screen: {:?}", "text:said:contact 1", app.screen().texts());
}
