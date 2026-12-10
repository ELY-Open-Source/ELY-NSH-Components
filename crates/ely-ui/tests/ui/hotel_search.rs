//! 1793 HotelSearch: generated from compose; renders and answers its checks.

use ely_travel::{hotel_search};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hotel_search().recent(vec!["Lisbon".into()]))))
}

#[test]
fn hotel_search_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/lisbon/i").unwrap(), "missing {}; on screen: {:?}", "text:/lisbon/i", app.screen().texts());
}
