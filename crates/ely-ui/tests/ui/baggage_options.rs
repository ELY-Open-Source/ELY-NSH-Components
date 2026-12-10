//! 1790 BaggageOptions: generated from compose; renders and answers its checks.

use ely_travel::{baggage_options};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(baggage_options().bags(vec!["Hold bag 23 kg".into()]).on_change(move |v: &Vec<String>| said.set(format!("bags {}", v.len()).into())))))
}

#[test]
fn baggage_options_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/hold bag 23 kg/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:bags 1").unwrap(), "missing {}; on screen: {:?}", "text:said:bags 1", app.screen().texts());
}
