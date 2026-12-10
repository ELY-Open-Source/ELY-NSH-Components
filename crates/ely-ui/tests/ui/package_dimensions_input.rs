//! 0718 PackageDimensionsInput: generated from compose; renders and answers its checks.

use ely_logistics::{package_dimensions_input};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(package_dimensions_input().value(vec![40.0, 30.0, 20.0, 5.0])))
}

#[test]
fn package_dimensions_input_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Dimensional weight 4.8 kg").unwrap(), "missing {}; on screen: {:?}", "label:Dimensional weight 4.8 kg", app.screen().texts());
}
