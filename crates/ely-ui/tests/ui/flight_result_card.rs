//! 1787 FlightResultCard: generated from compose; renders and answers its checks.

use ely_travel::{flight_result_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(flight_result_card().times("07:05 – 10:15").stops(1).on_select(move || said.set("select".into())))))
}

#[test]
fn flight_result_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:1 STOP").unwrap(), "missing {}; on screen: {:?}", "text:1 STOP", app.screen().texts());
    app.press("text:SELECT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:select").unwrap(), "missing {}; on screen: {:?}", "text:said:select", app.screen().texts());
}
