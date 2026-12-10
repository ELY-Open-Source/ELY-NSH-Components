//! 1794 HotelCard: generated from compose; renders and answers its checks.

use ely_travel::{hotel_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(hotel_card().name("Casa do Rio").on_view(move || said.set("view".into())))))
}

#[test]
fn hotel_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:VIEW ROOMS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view").unwrap(), "missing {}; on screen: {:?}", "text:said:view", app.screen().texts());
}
