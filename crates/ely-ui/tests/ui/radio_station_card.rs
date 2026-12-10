//! 2009 RadioStationCard: generated from compose; renders and answers its checks.

use ely_media::{radio_station_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(radio_station_card().frequency("98.4").band("FM").on_play(move |v: &bool| said.set(format!("on {v}").into())))))
}

#[test]
fn radio_station_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Radio power").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:on true").unwrap(), "missing {}; on screen: {:?}", "text:said:on true", app.screen().texts());
}
