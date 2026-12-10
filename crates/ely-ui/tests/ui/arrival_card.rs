//! 1651 ArrivalCard: generated from compose; renders and answers its checks.

use ely_car::{arrival_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(arrival_card().place("Harbour Market").on_park(move || said.set("park".into())))))
}

#[test]
fn arrival_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FIND PARKING").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:park").unwrap(), "missing {}; on screen: {:?}", "text:said:park", app.screen().texts());
}
