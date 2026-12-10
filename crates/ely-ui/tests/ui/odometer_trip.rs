//! 1626 OdometerTrip: generated from compose; renders and answers its checks.

use ely_car::{odometer_trip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(odometer_trip().total(48213.0).trips(vec![128, 2041]).on_trip(move |i: &u32| said.set(format!("trip {i}").into())))))
}

#[test]
fn odometer_trip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:TRIP B").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:trip 1").unwrap(), "missing {}; on screen: {:?}", "text:said:trip 1", app.screen().texts());
}
