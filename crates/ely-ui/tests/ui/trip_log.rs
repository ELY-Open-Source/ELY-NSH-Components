//! 1721 TripLog: generated from compose; renders and answers its checks.

use ely_car::{trip_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(trip_log().trips(vec!["Home to Office".into()]).times(vec!["08:12".into()]))))
}

#[test]
fn trip_log_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/home to office/i").unwrap(), "missing {}; on screen: {:?}", "text:/home to office/i", app.screen().texts());
}
