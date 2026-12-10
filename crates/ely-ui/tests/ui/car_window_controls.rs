//! 1677 CarWindowControls: generated from compose; renders and answers its checks.

use ely_car::{car_window_controls};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(car_window_controls().open(vec![0.0, 20.0, 0.0, 0.0]).on_all(move |i: &u32| said.set(format!("all {i}").into())))))
}

#[test]
fn car_window_controls_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:CLOSE ALL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:all 0").unwrap(), "missing {}; on screen: {:?}", "text:said:all 0", app.screen().texts());
}
