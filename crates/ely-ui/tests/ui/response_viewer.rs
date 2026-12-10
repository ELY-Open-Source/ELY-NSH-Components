//! 1217 ResponseViewer: generated from compose; renders and answers its checks.

use ely_devtools::{response_viewer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1200.0)).child(response_viewer().status(404).millis(42.0).bytes(2048.0).body("{\"error\": \"none\"}").headers(vec!["Content-Type: application/json".into()]))))
}

#[test]
fn response_viewer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:404").unwrap(), "missing {}; on screen: {:?}", "text:404", app.screen().texts());
    app.press("text:HEADERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:application/json").unwrap(), "missing {}; on screen: {:?}", "text:application/json", app.screen().texts());
}
