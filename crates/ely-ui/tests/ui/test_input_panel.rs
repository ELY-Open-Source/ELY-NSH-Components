//! 2619 TestInputPanel: generated from compose; renders and answers its checks.

use ely_ai::{test_input_panel};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(test_input_panel().input("{\"city\": \"Lisbon\"}").output("{\"ok\": true}").on_run(move |v: &String| said.set(format!("run {}", v.len()).into())))))
}

#[test]
fn test_input_panel_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:RUN TEST").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:run 18").unwrap(), "missing {}; on screen: {:?}", "text:said:run 18", app.screen().texts());
}
