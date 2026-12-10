//! 2101 AccessibilityGame: generated from compose; renders and answers its checks.

use ely_game::{accessibility_game};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(accessibility_game().on_filter(move |i: &u32| said.set(format!("filter {i}").into())))))
}

#[test]
fn accessibility_game_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:PROTANOPIA").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:filter 1").unwrap(), "missing {}; on screen: {:?}", "text:said:filter 1", app.screen().texts());
}
