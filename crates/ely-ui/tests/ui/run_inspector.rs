//! 2612 RunInspector: generated from compose; renders and answers its checks.

use ely_ai::{run_inspector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(run_inspector().nodes(vec!["Trigger".into(), "LLM".into()]).times(vec!["0.1 s".into(), "1.4 s".into()]).outputs(vec!["{}".into(), "{\"text\": \"Booked\"}".into()]).total("1.5 s"))))
}

#[test]
fn run_inspector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^LLM$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:/Booked/").unwrap(), "missing {}; on screen: {:?}", "text:/Booked/", app.screen().texts());
}
