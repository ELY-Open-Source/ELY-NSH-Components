//! 2195 DigitalTwinView: generated from compose; renders and answers its checks.

use ely_industry::{digital_twin_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(digital_twin_view().name("Press 4").tags(vec!["Ram force".into()]).values(vec!["412 kN".into()]).on_layers(move |v: &Vec<String>| said.set(format!("layers {}", v.len()).into())))))
}

#[test]
fn digital_twin_view_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:412 kN").unwrap(), "missing {}; on screen: {:?}", "text:412 kN", app.screen().texts());
    app.press("text:THERMAL").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:layers 1").unwrap(), "missing {}; on screen: {:?}", "text:said:layers 1", app.screen().texts());
}
