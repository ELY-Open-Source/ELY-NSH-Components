//! 1193 RunnerStatus: generated from compose; renders and answers its checks.

use ely_devtools::{runner_status};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(900.0)).child(runner_status().names(vec!["linux-1".into(), "mac-1".into()]).states(vec![0, 2]).labels(vec!["x64".into(), "arm64".into()]).load(vec![vec![20.0, 30.0], vec![0.0, 0.0]]))))
}

#[test]
fn runner_status_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:OFFLINE").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(!app.screen().matches("text:linux-1").unwrap(), "still shows {}; on screen: {:?}", "text:linux-1", app.screen().texts());
    assert!(app.screen().matches("text:mac-1").unwrap(), "missing {}; on screen: {:?}", "text:mac-1", app.screen().texts());
}
