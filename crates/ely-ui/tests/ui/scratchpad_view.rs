//! 2559 ScratchpadView: generated from compose; renders and answers its checks.

use ely_ai::{scratchpad_view};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(scratchpad_view().value("- fares up 4%").updated("2 min ago"))))
}

#[test]
fn scratchpad_view_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:2 min ago").unwrap(), "missing {}; on screen: {:?}", "text:2 min ago", app.screen().texts());
}
