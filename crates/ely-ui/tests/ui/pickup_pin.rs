//! 1729 PickupPin: generated from compose; renders and answers its checks.

use ely_travel::{pickup_pin};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(pickup_pin().address("Gate 3").on_confirm(move || said.set("confirm".into())))))
}

#[test]
fn pickup_pin_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CONFIRM PICKUP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:confirm").unwrap(), "missing {}; on screen: {:?}", "text:said:confirm", app.screen().texts());
}
