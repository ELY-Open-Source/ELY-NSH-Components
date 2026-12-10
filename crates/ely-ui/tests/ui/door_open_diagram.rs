//! 1632 DoorOpenDiagram: generated from compose; renders and answers its checks.

use ely_car::{door_open_diagram};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(door_open_diagram().open(vec![2, 5]))))
}

#[test]
fn door_open_diagram_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:/Boot/i").unwrap(), "missing {}; on screen: {:?}", "label:/Boot/i", app.screen().texts());
}
