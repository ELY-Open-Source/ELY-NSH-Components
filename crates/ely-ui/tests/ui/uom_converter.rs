//! 0757 UomConverter: generated from compose; renders and answers its checks.

use ely_logistics::{uom_converter};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(uom_converter().units(vec!["EACH".into(), "CASE".into()]).sizes(vec![1.0, 12.0])))
}

#[test]
fn uom_converter_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Converted quantity 12.00 EACH").unwrap(), "missing {}; on screen: {:?}", "label:Converted quantity 12.00 EACH", app.screen().texts());
}
