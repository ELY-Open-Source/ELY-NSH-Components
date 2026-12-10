//! 1824 ItineraryTimeline: generated from compose; renders and answers its checks.

use ely_travel::{itinerary_timeline};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(itinerary_timeline().on_add(move || said.set("add".into())))))
}

#[test]
fn itinerary_timeline_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD ITEM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
