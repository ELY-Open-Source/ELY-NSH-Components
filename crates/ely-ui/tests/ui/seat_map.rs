//! 1789 SeatMap: generated from compose; renders and answers its checks.

use ely_travel::{seat_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(seat_map().rows(2).on_pick(move |v: &String| said.set(format!("seat {v}").into())))))
}

#[test]
fn seat_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^2B$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/said:seat 2B/i").unwrap(), "missing {}; on screen: {:?}", "text:/said:seat 2B/i", app.screen().texts());
}
