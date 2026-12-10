//! 1942 SafetyNumber: generated from compose; renders and answers its checks.

use ely_social::{safety_number};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(safety_number().name("Theo").number("12345 67890 11111 22222").on_scan(move || said.set("scan".into())))))
}

#[test]
fn safety_number_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:67890").unwrap(), "missing {}; on screen: {:?}", "text:67890", app.screen().texts());
    app.press("text:SCAN CODE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:scan").unwrap(), "missing {}; on screen: {:?}", "text:said:scan", app.screen().texts());
}
