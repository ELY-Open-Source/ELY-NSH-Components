//! 1674 SeatPosition: generated from compose; renders and answers its checks.

use ely_car::{seat_position};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(seat_position().position(vec![0.5, 0.4]).recline(105.0).on_memory(move |i: &u32| said.set(format!("memory {i}").into())))))
}

#[test]
fn seat_position_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:M2").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:memory 1").unwrap(), "missing {}; on screen: {:?}", "text:said:memory 1", app.screen().texts());
}
