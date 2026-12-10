//! 1738 InRideMap: generated from compose; renders and answers its checks.

use ely_travel::{in_ride_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(in_ride_map().turn("Left onto Mill Lane"))))
}

#[test]
fn in_ride_map_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/left onto mill lane/i").unwrap(), "missing {}; on screen: {:?}", "text:/left onto mill lane/i", app.screen().texts());
}
