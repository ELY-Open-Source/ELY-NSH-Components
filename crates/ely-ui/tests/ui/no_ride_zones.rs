//! 1774 NoRideZones: generated from compose; renders and answers its checks.

use ely_travel::{no_ride_zones};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(no_ride_zones().areas(vec!["Market Square".into()]).rules(vec![1]))))
}

#[test]
fn no_ride_zones_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/market square/i").unwrap(), "missing {}; on screen: {:?}", "text:/market square/i", app.screen().texts());
    assert!(app.screen().matches("text:SLOW ZONE").unwrap(), "missing {}; on screen: {:?}", "text:SLOW ZONE", app.screen().texts());
}
