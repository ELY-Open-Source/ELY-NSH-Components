//! 1819 MeasureDistance: generated from compose; renders and answers its checks.

use ely_travel::{measure_distance};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(measure_distance().on_key(move |i: &u32| said.set(format!("key {i}").into())))))
}

#[test]
fn measure_distance_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLEAR").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:key 1").unwrap(), "missing {}; on screen: {:?}", "text:said:key 1", app.screen().texts());
}
