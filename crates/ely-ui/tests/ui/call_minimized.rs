//! 1937 CallMinimized: generated from compose; renders and answers its checks.

use ely_social::{call_minimized};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(call_minimized().name("Mara").seconds(61).on_expand(move || said.set("expand".into())))))
}

#[test]
fn call_minimized_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("label:Expand call").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:expand").unwrap(), "missing {}; on screen: {:?}", "text:said:expand", app.screen().texts());
}
