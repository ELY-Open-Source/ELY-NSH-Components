//! 0907 ControlledSubstanceLog: generated from compose; renders and answers its checks.

use ely_medical::{controlled_substance_log};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(controlled_substance_log().drug("MORPHINE 10 MG").balance(24.0).on_count(move || said.set("count".into()))))
}

#[test]
fn controlled_substance_log_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:On-hand balance 24 tablets").unwrap(), "missing {}; on screen: {:?}", "label:On-hand balance 24 tablets", app.screen().texts());
    app.press("text:LOG COUNT").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:count").unwrap(), "missing {}; on screen: {:?}", "text:said:count", app.screen().texts());
}
