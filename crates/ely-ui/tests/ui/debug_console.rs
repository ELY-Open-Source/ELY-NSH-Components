//! 2178 DebugConsole: generated from compose; renders and answers its checks.

use ely_game::{debug_console};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(debug_console().lines(vec!["boot ok".into()]).connected(true).on_clear(move || said.set("clear".into())))))
}

#[test]
fn debug_console_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:boot ok").unwrap(), "missing {}; on screen: {:?}", "text:boot ok", app.screen().texts());
    app.press("label:Clear").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:clear").unwrap(), "missing {}; on screen: {:?}", "text:said:clear", app.screen().texts());
}
