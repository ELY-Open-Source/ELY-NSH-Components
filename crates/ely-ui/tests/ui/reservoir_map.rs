//! 2396 ReservoirMap: generated from compose; renders and answers its checks.

use ely_energy::{reservoir_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(reservoir_map().on_property(move |i: &u32| said.set(format!("property {i}").into())))))
}

#[test]
fn reservoir_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Permeability").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:property 2").unwrap(), "missing {}; on screen: {:?}", "text:said:property 2", app.screen().texts());
}
