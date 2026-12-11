//! 2407 GasComposition: generated from compose; renders and answers its checks.

use ely_energy::{gas_composition};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(gas_composition().quality(vec!["39.8 MJ/m³".into()]))))
}

#[test]
fn gas_composition_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:39.8 MJ/m³").unwrap(), "missing {}; on screen: {:?}", "text:39.8 MJ/m³", app.screen().texts());
}
