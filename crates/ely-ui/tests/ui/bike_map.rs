//! 1767 BikeMap: generated from compose; renders and answers its checks.

use ely_travel::{bike_map};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(bike_map().on_mode(move |i: &u32| said.set(format!("mode {i}").into())))))
}

#[test]
fn bike_map_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/Docks/i >> nth=0").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:mode 2").unwrap(), "missing {}; on screen: {:?}", "text:said:mode 2", app.screen().texts());
}
