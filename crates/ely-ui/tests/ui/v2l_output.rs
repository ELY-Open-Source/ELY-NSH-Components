//! 1704 V2lOutput: generated from compose; renders and answers its checks.

use ely_car::{v2l_output};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(v2l_output().floor(30.0).power(1.8).on_change(move |v: &bool| said.set(format!("output {v}").into())))))
}

#[test]
fn v2l_output_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:/Power output/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:output true").unwrap(), "missing {}; on screen: {:?}", "text:said:output true", app.screen().texts());
}
