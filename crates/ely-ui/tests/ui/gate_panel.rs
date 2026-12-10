//! 1354 GatePanel: generated from compose; renders and answers its checks.

use ely_audio::{gate_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gate_panel().samples(vec![0.0, 0.5, -0.5]).threshold(-40.0).open(true).range(40.0))))
}

#[test]
fn gate_panel_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Gate Open").unwrap(), "missing {}; on screen: {:?}", "label:Gate Open", app.screen().texts());
}
