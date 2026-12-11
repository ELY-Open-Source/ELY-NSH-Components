//! 2379 SolarSavings: generated from compose; renders and answers its checks.

use ely_energy::{solar_savings};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(solar_savings().savings(vec!["$84".into(), "$3,912".into()]))))
}

#[test]
fn solar_savings_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:$3,912").unwrap(), "missing {}; on screen: {:?}", "text:$3,912", app.screen().texts());
}
