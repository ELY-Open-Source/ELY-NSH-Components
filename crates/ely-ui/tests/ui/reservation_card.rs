//! 1827 ReservationCard: generated from compose; renders and answers its checks.

use ely_travel::{reservation_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reservation_card().code("HX7K2P").status(1).on_action(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn reservation_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:PENDING").unwrap(), "missing {}; on screen: {:?}", "text:PENDING", app.screen().texts());
    app.press("text:MANAGE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 0").unwrap(), "missing {}; on screen: {:?}", "text:said:key 0", app.screen().texts());
}
