//! 1791 BoardingPass: generated from compose; renders and answers its checks.

use ely_travel::{boarding_pass};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(boarding_pass().passenger("Mira Patel").code("M1PATEL"))))
}

#[test]
fn boarding_pass_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/mira patel/i").unwrap(), "missing {}; on screen: {:?}", "text:/mira patel/i", app.screen().texts());
}
