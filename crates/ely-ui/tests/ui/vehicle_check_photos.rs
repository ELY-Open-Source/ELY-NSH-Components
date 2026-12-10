//! 1778 VehicleCheckPhotos: generated from compose; renders and answers its checks.

use ely_travel::{vehicle_check_photos};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(vehicle_check_photos().on_add(move || said.set("add".into())))))
}

#[test]
fn vehicle_check_photos_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:ADD PHOTO").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:add").unwrap(), "missing {}; on screen: {:?}", "text:said:add", app.screen().texts());
}
