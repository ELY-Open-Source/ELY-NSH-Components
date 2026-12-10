//! 1737 VehiclePlate: generated from compose; renders and answers its checks.

use ely_travel::{vehicle_plate};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_plate().plate("LK24 ZRT").car("Blue saloon"))))
}

#[test]
fn vehicle_plate_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/blue saloon/i").unwrap(), "missing {}; on screen: {:?}", "text:/blue saloon/i", app.screen().texts());
}
