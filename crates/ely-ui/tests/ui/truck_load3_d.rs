//! 0762 TruckLoad3D: generated from compose; renders and answers its checks.

use ely_logistics::{truck_load3_d};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(truck_load3_d().pallets(vec![vec![1.2, 0.4, 0.0]]).used(0.42).on_view(move |i: &u32| said.set(format!("view {i}").into()))))
}

#[test]
fn truck_load3_d_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SIDE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:view 1").unwrap(), "missing {}; on screen: {:?}", "text:said:view 1", app.screen().texts());
}
