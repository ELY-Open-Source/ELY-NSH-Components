//! 1635 SearchDestination: generated from compose; renders and answers its checks.

use ely_car::{search_destination};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(search_destination().recent(vec!["Station Road".into()]))))
}

#[test]
fn search_destination_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:STATION ROAD").unwrap(), "missing {}; on screen: {:?}", "text:STATION ROAD", app.screen().texts());
}
