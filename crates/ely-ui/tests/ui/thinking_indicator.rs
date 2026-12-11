//! 2530 ThinkingIndicator: generated from compose; renders and answers its checks.

use ely_ai::{thinking_indicator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(thinking_indicator().phase("Reading 3 files").elapsed(4.2))))
}

#[test]
fn thinking_indicator_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:/^Reading 3 files$/i").unwrap(), "missing {}; on screen: {:?}", "text:/^Reading 3 files$/i", app.screen().texts());
    assert!(app.screen().matches("text:4.2").unwrap(), "missing {}; on screen: {:?}", "text:4.2", app.screen().texts());
}
