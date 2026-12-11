//! 2557 TerminalTrace: generated from compose; renders and answers its checks.

use ely_ai::{terminal_trace};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(terminal_trace().lines(vec!["npm test".into(), "42 passed".into()]).exit("0").duration("3.1 s"))))
}

#[test]
fn terminal_trace_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:42 passed").unwrap(), "missing {}; on screen: {:?}", "text:42 passed", app.screen().texts());
    assert!(app.screen().matches("text:/3\\.1 s/i").unwrap(), "missing {}; on screen: {:?}", "text:/3\\.1 s/i", app.screen().texts());
}
