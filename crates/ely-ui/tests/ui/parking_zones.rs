//! 1773 ParkingZones: generated from compose; renders and answers its checks.

use ely_travel::{parking_zones};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(parking_zones().zones(vec!["Station Square".into()]).hours(vec!["8".into()]).values(vec![vec![0.4]]))))
}

#[test]
fn parking_zones_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/station square/i").unwrap(), "missing {}; on screen: {:?}", "text:/station square/i", app.screen().texts());
}
