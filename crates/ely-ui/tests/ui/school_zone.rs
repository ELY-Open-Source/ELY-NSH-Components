//! 2488 SchoolZone: generated from compose; renders and answers its checks.

use ely_gov::{school_zone};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(school_zone().school("Elm Primary").limit("30").live(true).hours(vec!["07:30-09:00".into()]).speeds(vec![28.0, 33.0]))))
}

#[test]
fn school_zone_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Elm Primary$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Elm Primary$/i", app.screen().texts());
    assert!(app.screen().matches("text:/^07:30-09:00$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^07:30-09:00$/i", app.screen().texts());
    assert!(app.screen().matches("label:/Zone beacons Active/i").unwrap(), "missing {}; on screen: {:?}", "label:/Zone beacons Active/i", app.screen().texts());
}
