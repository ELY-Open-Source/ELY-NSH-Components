//! 1627 OutsideTemp: generated from compose; renders and answers its checks.

use ely_car::{outside_temp};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(outside_temp().celsius(2.5))))
}

#[test]
fn outside_temp_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Ice risk/i").unwrap(), "missing {}; on screen: {:?}", "label:/Ice risk/i", app.screen().texts());
}
