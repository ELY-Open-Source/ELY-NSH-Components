//! 1298 MasterBus: generated from compose; renders and answers its checks.

use ely_audio::{master_bus};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(master_bus().levels(vec![-3.0, -2.0]).fader(0.0).peak(-1.2).on_limit(move |v: &bool| said.set(format!("limit {v}").into())))))
}

#[test]
fn master_bus_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-1.2").unwrap(), "missing {}; on screen: {:?}", "text:-1.2", app.screen().texts());
    app.press("label:Master limiter").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:limit true").unwrap(), "missing {}; on screen: {:?}", "text:said:limit true", app.screen().texts());
}
